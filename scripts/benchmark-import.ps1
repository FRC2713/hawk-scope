#requires -Version 7.0
<#
.SYNOPSIS
Build once, then benchmark sequentially in new disposable libraries.
.EXAMPLE
pwsh scripts/benchmark-import.ps1 -CaseSet synthetic -Runs 1 -Warmups 0
.EXAMPLE
pwsh scripts/benchmark-import.ps1 -CaseSet screening -Sweep
.NOTES
Corpus smoke is opt-in and always one run without warmup. This measures the
example process, not desktop review latency. Compilation and external hashes
are excluded from process timing; internal phase timings come from the example.
All outputs are retained. No library or input is removed or modified by this runner.
#>
[CmdletBinding()]
param(
    [ValidateSet('writer', 'core', 'review')][string]$BenchmarkKind = 'writer',
    [ValidateSet('synthetic', 'screening', 'corpus')][string]$CaseSet = 'synthetic',
    [ValidateSet('per-field', 'wide-arrow', 'narrow-arrow', 'narrow-parquet', 'payload-arrow', 'payload-parquet')]
    [string[]]$Modes = @('per-field', 'wide-arrow', 'narrow-arrow', 'narrow-parquet'),
    [ValidateRange(1, 5)][int]$Runs = 5,
    [ValidateRange(0, 1)][int]$Warmups = 1,
    [ValidateRange(1, 4096)][int]$Fields = 24,
    [ValidateRange(1, 1000000)][int]$Rows = 512,
    [ValidateSet(1, 10, 50)][int]$Sources = 1,
    [ValidateSet(2048, 8192)][int]$BatchRows = 2048,
    [ValidateSet(16, 64)][int]$BatchMiB = 16,
    [switch]$Sweep,
    [switch]$Compat,
    [switch]$RawCompat,
    [ValidateRange(1, 1800)][int]$TimeoutSeconds = 180,
    [ValidateRange(1, 14400)][int]$TotalTimeoutSeconds = 1800,
    [ValidateRange(0, 64)][int]$MinimumFreeGiB = 5,
    [string]$Manifest,
    [string]$SourceRoot,
    [string]$OutputRoot,
    [string]$TargetDir,
    [string]$Executable,
    [switch]$SkipBuild,
    [switch]$PlanOnly
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path $PSScriptRoot -Parent
if (-not $Manifest) { $Manifest = Join-Path $repo '_bmad-output/initiative-telemetry-catalog/research-import-throughput/corpus-manifest.json' }
if (-not $OutputRoot) { $OutputRoot = Join-Path ([IO.Path]::GetTempPath()) ('hawk-import-benchmark-' + [guid]::NewGuid().ToString('N')) }
$OutputRoot = [IO.Path]::GetFullPath($OutputRoot)
if (Test-Path -LiteralPath $OutputRoot) { throw "Output root must not exist: $OutputRoot" }
if (-not $TargetDir) {
    $TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repo 'target' }
}
$TargetDir = [IO.Path]::GetFullPath($TargetDir)
$example = if ($BenchmarkKind -eq 'writer') { 'import_benchmark' } else { 'import_application_benchmark' }
if (-not $Executable) { $Executable = Join-Path $TargetDir "release/examples/$example.exe" }
$Executable = [IO.Path]::GetFullPath($Executable)
$candidateModes = $Modes
if ($BenchmarkKind -ne 'writer') {
    if ($Sweep -or ($CaseSet -ne 'synthetic' -and $Sources -ne 1)) { throw 'Application benchmarks do not support batch sweeps or real-input prepopulation.' }
    if ($CaseSet -eq 'synthetic' -and ($Fields -ne 24 -or $Rows -ne 512)) { throw 'Application growth uses the fixed 24-field/512-hot-sample mixed fixture.' }
    $candidateModes = @($BenchmarkKind)
}
if ($CaseSet -eq 'corpus') {
    $Runs = 1; $Warmups = 0
    if ($Sweep -or $Sources -ne 1) { throw 'Corpus is a single bounded smoke: no sweep or prepopulation.' }
}
if ($CaseSet -ne 'synthetic' -and $Sources -ne 1) { throw 'Real-input prepopulation could duplicate content; use synthetic sources for schema-growth measurements.' }
$cases = @([pscustomobject]@{ id = 'synthetic'; path = $null })
if ($CaseSet -ne 'synthetic') {
    $corpus = Get-Content -LiteralPath $Manifest -Raw | ConvertFrom-Json
    if (-not $SourceRoot) { $SourceRoot = $corpus.source_root }
    $cases = @(foreach ($entry in $corpus.entries) {
        if ($CaseSet -notin $entry.role.Split(',')) { continue }
        $path = [IO.Path]::GetFullPath((Join-Path $SourceRoot $entry.relative_path))
        $file = Get-Item -LiteralPath $path
        if ($file.Length -ne $entry.bytes -or $file.Length -gt 64MB) { throw "Input size mismatch or exceeds 64 MiB cap: $path" }
        if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ine $entry.sha256) { throw "Input hash mismatch: $path" }
        [pscustomobject]@{ id = $entry.id; path = $path; bytes = $entry.bytes; sha256 = $entry.sha256 }
    })
    if ($cases.Count -eq 0) { throw 'No matching corpus entries.' }
}
if ($BenchmarkKind -ne 'writer' -and $CaseSet -eq 'corpus') {
    $cases = @([pscustomobject]@{ id = 'three-match-corpus'; path = @($cases.path); inputs = $cases })
}
$rowLimits = if ($Sweep) { @(2048, 8192) } else { @($BatchRows) }
$byteLimits = if ($Sweep) { @(16, 64) } else { @($BatchMiB) }
$jobs = @(foreach ($case in $cases) {
    foreach ($rowLimit in $rowLimits) { foreach ($byteLimit in $byteLimits) {
        for ($round = -$Warmups; $round -lt $Runs; $round++) {
            # Rotate candidate order to avoid always measuring the same mode first.
            for ($offset = 0; $offset -lt $candidateModes.Count; $offset++) {
                $mode = $candidateModes[($offset + $round + $Warmups) % $candidateModes.Count]
                [pscustomobject]@{ case = $case; mode = $mode; batch_rows = $rowLimit; batch_mib = $byteLimit; round = $round; warmup = ($round -lt 0) }
            }
        }
    } }
})
if ($PlanOnly) {
    [pscustomobject]@{ output_root = $OutputRoot; executable = $Executable; process_count = $jobs.Count; compatibility_probe = [bool]$Compat; raw_compatibility_probe = [bool]$RawCompat; jobs = $jobs } | ConvertTo-Json -Depth 8
    return
}
New-Item -ItemType Directory -Path $OutputRoot | Out-Null
function Assert-FreeSpace {
    $volume = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($OutputRoot))
    if ($volume.AvailableFreeSpace -lt $MinimumFreeGiB * 1GB) { throw "Benchmark volume has less than $MinimumFreeGiB GiB free; retained results: $OutputRoot" }
}
function Get-BenchmarkMachine {
    $machine = [ordered]@{
        os_description = [Runtime.InteropServices.RuntimeInformation]::OSDescription
        os_architecture = [Runtime.InteropServices.RuntimeInformation]::OSArchitecture.ToString()
        process_architecture = [Runtime.InteropServices.RuntimeInformation]::ProcessArchitecture.ToString()
        logical_processors_available_to_process = [Environment]::ProcessorCount
        cpu_models = $null
        system_logical_processors = $null
        physical_ram_bytes = $null
        hardware_inventory_status = 'unavailable'
        benchmark_volume_available_bytes = $null
        disk_inventory_status = 'unavailable'
    }
    if ($IsWindows) {
        try {
            $processors = @(Get-CimInstance -ClassName Win32_Processor -ErrorAction Stop)
            $system = Get-CimInstance -ClassName Win32_ComputerSystem -ErrorAction Stop
            $machine.cpu_models = @($processors | Select-Object -ExpandProperty Name -Unique)
            $machine.system_logical_processors = ($processors | Measure-Object NumberOfLogicalProcessors -Sum).Sum
            $machine.physical_ram_bytes = [long]$system.TotalPhysicalMemory
            $machine.hardware_inventory_status = 'available: Windows CIM'
        } catch {
            # Never include exception details: providers can expose machine/user names.
            $machine.hardware_inventory_status = 'unavailable: Windows CIM query failed'
        }
    }
    try {
        $volume = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($OutputRoot))
        $machine.benchmark_volume_available_bytes = $volume.AvailableFreeSpace
        $machine.disk_inventory_status = 'available: System.IO.DriveInfo'
    } catch { $machine.disk_inventory_status = 'unavailable: volume query failed' }
    [pscustomobject]$machine
}
Assert-FreeSpace
Push-Location $repo
try {
    if (-not $SkipBuild) {
        & cargo build --locked --release --no-default-features --example $example --target-dir $TargetDir *> (Join-Path $OutputRoot 'build.log')
        if ($LASTEXITCODE -ne 0) { throw "Release build failed; see $OutputRoot/build.log" }
    }
    if (-not (Test-Path -LiteralPath $Executable -PathType Leaf)) { throw "Missing benchmark executable: $Executable" }
    $runtimeFiles = @(Get-ChildItem -LiteralPath (Join-Path $repo 'runtime') -Recurse -File | Select-Object -ExpandProperty FullName)
    if ($env:HAWK_SCOPE_RUNTIME) { $runtimeFiles += @(Get-ChildItem -LiteralPath $env:HAWK_SCOPE_RUNTIME -File | Select-Object -ExpandProperty FullName) }
    $fingerprints = @(foreach ($file in @($Executable, (Join-Path $repo 'Cargo.lock')) + $runtimeFiles) {
        [pscustomobject]@{ path = $file; sha256 = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() }
    })
    $sourceFiles = @('Cargo.toml', '.cargo/config.toml', 'src/core/import.rs', 'src/core/query.rs', 'src/core/storage.rs') | ForEach-Object { Join-Path $repo $_ }
    $sourceFiles += @(foreach ($directory in @('examples', 'tests/common', 'scripts')) {
        Get-ChildItem -LiteralPath (Join-Path $repo $directory) -Recurse -File |
            Where-Object { $_.Extension -in @('.rs', '.ps1', '.py', '.sh') } |
            Select-Object -ExpandProperty FullName
    })
    $sourceFingerprints = @(foreach ($file in @($sourceFiles | Sort-Object -Unique)) {
        $sourceFile = Get-Item -LiteralPath $file
        [pscustomobject]@{
            path = [IO.Path]::GetRelativePath($repo, $file).Replace('\', '/')
            bytes = $sourceFile.Length
            last_write_utc = $sourceFile.LastWriteTimeUtc.ToString('o')
            sha256 = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
        }
    })
    $executableWriteTime = (Get-Item -LiteralPath $Executable).LastWriteTimeUtc
    $newerSources = @($sourceFingerprints | Where-Object { [datetime]$_.last_write_utc -gt $executableWriteTime } | Select-Object -ExpandProperty path)
    $metadata = [ordered]@{
        started_utc = [DateTime]::UtcNow.ToString('o'); revision = (& git rev-parse HEAD); case_set = $CaseSet; benchmark_kind = $BenchmarkKind
        executable = $Executable; skip_build = [bool]$SkipBuild; fingerprints = $fingerprints
        source_fingerprints = $sourceFingerprints
        source_fingerprint_scope = 'Selected source/configuration/fixture/script files at run start, hashes only. With SkipBuild these do not prove the executable was compiled from the current working tree.'
        executable_last_write_utc = $executableWriteTime.ToString('o')
        source_newer_than_executable = $newerSources
        source_timestamp_note = 'Modification times are a warning heuristic, not build provenance. Newer sources do not block a run; the executable hash identifies the binary actually used.'
        runtime_override = $env:HAWK_SCOPE_RUNTIME
        child_runtime_directory = (Join-Path $repo 'runtime/windows_amd64')
        fields = $Fields; rows = $Rows; sources = $Sources; runs = $Runs; warmups = $Warmups; compatibility_probe = [bool]$Compat
        raw_compatibility_probe = [bool]$RawCompat
        timeout_seconds = $TimeoutSeconds; total_timeout_seconds = $TotalTimeoutSeconds
        application_shutdown_grace_seconds = 10
        test_machine = (Get-BenchmarkMachine)
        contention_note = 'No idle-state guarantee. Keep other builds/tests/imports closed during comparison; this runner does not stop other processes or collect process command lines.'
        cache_scope = 'Warm/unspecified OS cache; no cold-cache claim. Input hashing precedes runs.'
        timing_scope = 'Process wall includes setup/verification; use child phase fields for ingestion. Writer prototype does not measure desktop review; application review mode measures the review workflow, not rendered GUI latency.'
        peak_scope = 'Maximum sampled OS PeakWorkingSet64 (50 ms polling); process lifetime includes verification; not a writer-only allocation bound.'
        corpus_scope = 'Application corpus imports all three inputs into one library. Writer corpus uses a fresh library per input; it is not an accumulated three-source benchmark.'
        cases = $cases; jobs = $jobs
    }
    $metadata | ConvertTo-Json -Depth 9 | Set-Content -LiteralPath (Join-Path $OutputRoot 'run-manifest.json') -Encoding utf8
    $allResults = [Collections.Generic.List[object]]::new()
    $expectedRuntime = $null
    $suiteClock = [Diagnostics.Stopwatch]::StartNew()
    foreach ($job in $jobs) {
        Assert-FreeSpace
        if ($suiteClock.Elapsed.TotalSeconds -ge $TotalTimeoutSeconds) { throw "Suite timeout; retained results: $OutputRoot" }
        $runId = '{0:D4}-{1}-{2}' -f $allResults.Count, $job.case.id, $job.mode
        $runDir = Join-Path $OutputRoot $runId
        New-Item -ItemType Directory -Path $runDir | Out-Null
        $arguments = @('--mode', $job.mode, '--output', (Join-Path $runDir 'library'), '--fields', "$Fields", '--rows', "$Rows", '--batch-rows', "$($job.batch_rows)", '--batch-mib', "$($job.batch_mib)", '--sources', "$Sources")
        if ($BenchmarkKind -ne 'writer') { $arguments = @('--mode', $BenchmarkKind, '--library', (Join-Path $runDir 'library'), '--timeout-seconds', "$TimeoutSeconds") }
        if ($BenchmarkKind -ne 'writer' -and $CaseSet -eq 'synthetic') { $arguments += @('--synthetic-sources', "$Sources") }
        foreach ($inputPath in @($job.case.path)) { if ($inputPath) { $arguments += @('--input', $inputPath) } }
        if ($Compat -and $BenchmarkKind -eq 'writer' -and $job.mode -in @('narrow-arrow', 'narrow-parquet', 'payload-arrow', 'payload-parquet')) { $arguments += '--compat' }
        if ($RawCompat -and $BenchmarkKind -eq 'writer' -and $job.mode -in @('payload-arrow', 'payload-parquet')) { $arguments += '--raw-compat' }
        $info = [Diagnostics.ProcessStartInfo]::new($Executable)
        $info.WorkingDirectory = $repo
        $info.Environment['HAWK_SCOPE_RUNTIME'] = Join-Path $repo 'runtime/windows_amd64'
        $info.UseShellExecute = $false; $info.CreateNoWindow = $true
        $info.RedirectStandardOutput = $true; $info.RedirectStandardError = $true
        foreach ($argument in $arguments) { $info.ArgumentList.Add($argument) }
        $process = [Diagnostics.Process]::new(); $process.StartInfo = $info
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $peak = 0L; $timedOut = $false; $started = $false
        $processDeadline = $TimeoutSeconds + $(if ($BenchmarkKind -eq 'writer') { 0 } else { 10 })
        try {
            if (-not $process.Start()) { throw 'Unable to start benchmark.' }
            $started = $true
            $stdoutTask = $process.StandardOutput.ReadToEndAsync()
            $stderrTask = $process.StandardError.ReadToEndAsync()
            while (-not $process.HasExited) {
                $process.Refresh()
                try { $peak = [Math]::Max($peak, $process.PeakWorkingSet64) } catch [InvalidOperationException] { } catch [ComponentModel.Win32Exception] { }
                if ($clock.Elapsed.TotalSeconds -ge $processDeadline -or $suiteClock.Elapsed.TotalSeconds -ge $TotalTimeoutSeconds) {
                    $timedOut = $true
                    try { $process.Kill($true) } catch [InvalidOperationException] { }
                    break
                }
                [void]$process.WaitForExit(50)
            }
            $process.WaitForExit(); $clock.Stop()
            $stdout = $stdoutTask.GetAwaiter().GetResult(); $stderr = $stderrTask.GetAwaiter().GetResult()
            $stdout | Set-Content -LiteralPath (Join-Path $runDir 'stdout.txt') -Encoding utf8
            $stderr | Set-Content -LiteralPath (Join-Path $runDir 'stderr.txt') -Encoding utf8
            $payload = $null; $parseError = $null
            if (-not [string]::IsNullOrWhiteSpace($stdout)) {
                try {
                    $payload = $stdout.Trim() | ConvertFrom-Json -ErrorAction Stop
                    if ($process.ExitCode -eq 0 -and -not $timedOut) {
                        if ($BenchmarkKind -eq 'writer') {
                            if ($payload.exact_check -ne 'pass') { throw 'Exact verification did not pass.' }
                            $runtimeSignature = (@($payload.engine, $payload.runtime_hashes) | ConvertTo-Json -Depth 6 -Compress)
                            if ($expectedRuntime -and $runtimeSignature -cne $expectedRuntime) { throw 'Engine/runtime fingerprints changed between runs.' }
                            $expectedRuntime = $runtimeSignature
                        } elseif (-not $payload.complete) { throw 'Application import did not complete.' }
                    }
                } catch { $parseError = $_.Exception.Message }
            } else { $parseError = 'Child produced no JSON result.' }
            $result = [pscustomobject]@{
                id = $runId; case = $job.case.id; mode = $job.mode; round = $job.round; warmup = $job.warmup
                batch_rows = $job.batch_rows; batch_mib = $job.batch_mib; sources = $Sources
                wall_seconds = $clock.Elapsed.TotalSeconds; peak_working_set_bytes = $peak
                exit_code = $process.ExitCode; timed_out = $timedOut; parse_error = $parseError; result = $payload
                arguments = $arguments
            }
            $allResults.Add($result)
            $result | ConvertTo-Json -Depth 20 -Compress | Add-Content -LiteralPath (Join-Path $OutputRoot 'results.jsonl') -Encoding utf8
            Write-Host "$runId : $([Math]::Round($clock.Elapsed.TotalSeconds, 3)) s, peak $peak bytes, exit $($process.ExitCode)"
            if ($timedOut -or $process.ExitCode -ne 0 -or $parseError) { throw "Benchmark failed; inspect $runDir (no further runs started)." }
        } finally {
            if ($started -and -not $process.HasExited) {
                try { $process.Kill($true) } catch [InvalidOperationException] { }
                $process.WaitForExit()
            }
            $process.Dispose()
        }
    }
    & (Join-Path $PSScriptRoot 'summarize-import-benchmark.ps1') -ResultsPath (Join-Path $OutputRoot 'results.jsonl')
    Write-Output "Benchmark results: $OutputRoot"
} finally { Pop-Location }

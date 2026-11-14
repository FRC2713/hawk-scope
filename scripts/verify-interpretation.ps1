param(
    [string]$Executable = "$PSScriptRoot/../target/debug/hawk-scope.exe",
    [string]$EvidenceDirectory = "$PSScriptRoot/../target/interpretation-$(Get-Date -Format yyyyMMdd-HHmmss)"
)
$ErrorActionPreference = 'Stop'
$executablePath = (Resolve-Path -LiteralPath $Executable).Path
$evidencePath = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $evidencePath) { throw 'Evidence directory must be new' }
New-Item -ItemType Directory -Path $evidencePath | Out-Null
$libraryPath = Join-Path $evidencePath 'library'
$operations = [Collections.Generic.List[object]]::new()
function Invoke-Hawk([string[]]$Arguments) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $info = New-Object Diagnostics.ProcessStartInfo
    $info.FileName = $executablePath
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    # SQL is passed in a file. Windows paths cannot contain quotes; reject any
    # unexpected quote rather than attempting a second command interpreter.
    $allArgs = @('--library', $libraryPath, '--timeout-seconds', '30') + $Arguments
    foreach ($argument in $allArgs) { if ($argument.Contains('"')) { throw 'Unexpected quote in argument' } }
    $info.Arguments = ($allArgs | ForEach-Object { '"' + $_ + '"' }) -join ' '
    $process = [Diagnostics.Process]::Start($info)
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    try {
        if (-not $process.WaitForExit(30000)) {
            $process.Kill()
            $process.WaitForExit()
            throw "30-second command deadline exceeded: $Arguments"
        }
        $result = $stdout.Result | ConvertFrom-Json
        $timer.Stop()
        $operations.Add([ordered]@{arguments=$Arguments; seconds=$timer.Elapsed.TotalSeconds; exit_code=$process.ExitCode; response=$result})
        $operations | ConvertTo-Json -Depth 40 | Set-Content -LiteralPath (Join-Path $evidencePath 'operations.json') -Encoding UTF8
        if ($process.ExitCode -ne 0 -or -not $result.ok) { throw "Command failed: $Arguments $($stderr.Result) $($result.error.message)" }
        if ($timer.Elapsed.TotalSeconds -gt 30) { throw 'Operation exceeded 30-second budget' }
        return $result
    } finally { $process.Dispose() }
}
function Write-Record([IO.BinaryWriter]$Writer, [uint32]$Entry, [uint64]$Time, [byte[]]$Payload) {
    $Writer.Write([byte]0x7f)
    $Writer.Write($Entry)
    $Writer.Write([uint32]$Payload.Length)
    $Writer.Write($Time)
    $Writer.Write($Payload)
}

function Write-Start([IO.BinaryWriter]$Writer, [uint32]$Entry, [string]$Name, [string]$Kind) {
    $buffer = New-Object IO.MemoryStream
    $payload = New-Object IO.BinaryWriter($buffer)
    try {
        $payload.Write([byte]0)
        $payload.Write($Entry)
        foreach ($value in @($Name, $Kind, '')) {
            $encoded = [Text.Encoding]::UTF8.GetBytes($value)
            $payload.Write([uint32]$encoded.Length)
            $payload.Write($encoded)
        }
        $payload.Flush()
        Write-Record $Writer 0 0 $buffer.ToArray()
    } finally {
        $payload.Dispose()
        $buffer.Dispose()
    }
}


function Write-Fixture([string]$Path, [object[]]$Rows) {
    $stream = [IO.File]::Open($Path, [IO.FileMode]::CreateNew)
    $writer = New-Object IO.BinaryWriter($stream)
    try {
        $writer.Write([Text.Encoding]::ASCII.GetBytes('WPILOG'))
        $writer.Write([uint16]0x0100)
        $writer.Write([uint32]0)
        Write-Start $writer 1 'x' 'int64'
        Write-Start $writer 2 'y' 'int64'
        foreach ($row in $Rows) { Write-Record $writer ([uint32]$row[0]) ([uint64]$row[1]) ([BitConverter]::GetBytes([int64]$row[2])) }
    } finally { $writer.Dispose(); $stream.Dispose() }
}
$a = Join-Path $evidencePath 'interpretation-session-a.wpilog'
$b = Join-Path $evidencePath 'interpretation-session-b.wpilog'
Write-Fixture $a @(@(1,10,9007199254740993L),@(1,10,42),@(2,15,7),@(2,20,8),@(2,2,9),@(1,3,5))
Write-Fixture $b @(@(2,10,11),@(1,12,6))
$robot = (Invoke-Hawk @('robot','create','--name','Interpretation','--season','2026')).data.robot_id
$first = (Invoke-Hawk @('import','--robot',$robot,$a)).data.source_id
$second = (Invoke-Hawk @('import','--robot',$robot,$b)).data.source_id
$schema = (Invoke-Hawk @('schema','--robot',$robot)).data.fields
$names = @($schema.columns | ForEach-Object { $_.name })
$sourceIndex = [Array]::IndexOf($names,'source_id')
$nameIndex = [Array]::IndexOf($names,'name')
$columnIndex = [Array]::IndexOf($names,'column_name')
$relationIndex = [Array]::IndexOf($names,'analytical_relation')
if ($relationIndex -lt 0) { throw 'Analytical discovery missing' }
$branches = @()
$rawBranches = @()
$i=0
foreach ($source in @($first,$second)) {
    $i++
    $fields = @($schema.rows | Where-Object { $_[$sourceIndex] -eq $source })
    $x = @($fields | Where-Object { $_[$nameIndex] -eq 'x' })[0][$columnIndex]
    $y = @($fields | Where-Object { $_[$nameIndex] -eq 'y' })[0][$columnIndex]
    $relation = $fields[0][$relationIndex]
    $rawRelation = $fields[0][[Array]::IndexOf($names,'relation')]
    $rawBranches += "SELECT 'S$i' AS session,_hs_source_sequence AS sequence,_hs_source_time_us AS time,$x AS x,$y AS y FROM $rawRelation WHERE _hs_source_id='$source'"
    $branches += "SELECT 'S$i' AS session,_hs_source_sequence AS sequence,_hs_source_time_us AS time,_hs_segment_id AS segment,_hs_session_time_us AS session_time,_hs_offset_us AS offset,_hs_alignment_method AS method,_hs_uncertainty_us AS uncertainty,$x AS x,$y AS y,${x}_origin_sequence AS x_origin_sequence,${x}_origin_time_us AS x_origin_time,${y}_origin_sequence AS y_origin_sequence,${y}_origin_time_us AS y_origin_time FROM $relation WHERE _hs_source_id='$source'"
}
$sqlPath = Join-Path $evidencePath 'comparison.sql'
[IO.File]::WriteAllText($sqlPath, (($branches -join ' UNION ALL ') + ' ORDER BY session,sequence'), (New-Object Text.UTF8Encoding($false)))
$result = Invoke-Hawk @('query','--file',$sqlPath)
$expected = Get-Content -Raw -LiteralPath "$PSScriptRoot/../tests/fixtures/interpretation-expected.json" | ConvertFrom-Json
if (($result.data.rows | ConvertTo-Json -Depth 20 -Compress) -cne ($expected.rows | ConvertTo-Json -Depth 20 -Compress)) { throw 'Comparison does not match independent expected rows' }
$rawSqlPath = Join-Path $evidencePath 'raw-comparison.sql'
[IO.File]::WriteAllText($rawSqlPath, (($rawBranches -join ' UNION ALL ') + ' ORDER BY session,sequence'), (New-Object Text.UTF8Encoding($false)))
$rawResult = Invoke-Hawk @('query','--file',$rawSqlPath)
if (($rawResult.data.rows | ConvertTo-Json -Depth 20 -Compress) -cne ($expected.raw_rows | ConvertTo-Json -Depth 20 -Compress)) { throw 'Raw comparison does not match independent expected rows' }
Invoke-Hawk @('catalog','sources','--robot',$robot) | Out-Null
[ordered]@{scope='Agent-operated Windows CLI only; native smoke not performed';library=$libraryPath;robot=$robot;sql=$sqlPath;rows=8;maximum_seconds=($operations | ForEach-Object { $_.seconds } | Measure-Object -Maximum).Maximum} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $evidencePath 'verification.json') -Encoding UTF8
Write-Output "Verified eight exact analytical rows. Evidence: $evidencePath"

param(
    [Parameter(Mandatory = $true)][string]$PackageDirectory,
    [Parameter(Mandatory = $true)][string]$EvidenceDirectory
)
$ErrorActionPreference = 'Stop'
$packagePath = (Resolve-Path -LiteralPath $PackageDirectory).Path
$executable = Join-Path $packagePath 'hawk-scope.exe'
if (-not (Test-Path -LiteralPath $executable -PathType Leaf)) { throw 'Package must contain hawk-scope.exe' }
$adjacentRuntime = Join-Path $packagePath 'runtime/windows_amd64'
foreach ($relative in @('runtime/windows_amd64/ducklake.duckdb_extension', 'runtime/windows_amd64/sqlite_scanner.duckdb_extension', 'runtime/windows_amd64/manifest.json', 'package-manifest.json')) {
    if (-not (Test-Path -LiteralPath (Join-Path $packagePath $relative) -PathType Leaf)) {
        throw "Incomplete application package: $relative is missing"
    }
}
$runtimeManifest = Get-Content -LiteralPath (Join-Path $adjacentRuntime 'manifest.json') -Raw | ConvertFrom-Json
foreach ($extension in @('ducklake.duckdb_extension', 'sqlite_scanner.duckdb_extension')) {
    if ((Get-FileHash -LiteralPath (Join-Path $adjacentRuntime $extension)).Hash -ine $runtimeManifest.extensions.$extension) {
        throw "Packaged extension hash does not match its manifest: $extension"
    }
}
$evidencePath = [IO.Path]::GetFullPath($EvidenceDirectory)
if (Test-Path -LiteralPath $evidencePath) { throw 'EvidenceDirectory must be new; existing data is never overwritten' }
New-Item -ItemType Directory -Path $evidencePath | Out-Null
$libraryPath = Join-Path $evidencePath 'library'
$fixturePath = Join-Path $evidencePath 'acceptance.wpilog'

function Assert-Check([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Invoke-Hawk([string[]]$Arguments, [switch]$ExpectFailure) {
    $lines = & $executable --library $libraryPath --timeout-seconds 30 @Arguments
    $exitCode = $LASTEXITCODE
    $result = ($lines -join "`n") | ConvertFrom-Json
    if ($ExpectFailure) {
        Assert-Check ($exitCode -ne 0 -and -not $result.ok) "Expected refusal: $Arguments"
    } else {
        Assert-Check ($exitCode -eq 0 -and $result.ok) "Command failed: $Arguments; $($result.error.message)"
    }
    return $result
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

$stream = [IO.File]::Open($fixturePath, [IO.FileMode]::CreateNew)
$writer = New-Object IO.BinaryWriter($stream)
try {
    $writer.Write([Text.Encoding]::ASCII.GetBytes('WPILOG'))
    $writer.Write([uint16]0x0100)
    $writer.Write([uint32]0)
    Write-Start $writer 1 '/DriverStation/EventName' 'string'
    Write-Record $writer 1 1 ([Text.Encoding]::UTF8.GetBytes('PACKAGE-CHECK'))
    Write-Start $writer 2 '/DriverStation/MatchNumber' 'int64'
    Write-Record $writer 2 2 ([BitConverter]::GetBytes([int64]5))
    Write-Start $writer 3 '/DriverStation/MatchType' 'int64'
    Write-Record $writer 3 3 ([BitConverter]::GetBytes([int64]2))
    Write-Start $writer 4 '/value' 'int64'
    Write-Record $writer 4 10 ([BitConverter]::GetBytes([int64]9007199254740993))
    Write-Record $writer 4 10 ([BitConverter]::GetBytes([int64]42))
    Write-Start $writer 5 '/opaque' 'struct:Missing'
    Write-Record $writer 5 11 ([byte[]]@(0, 255, 1))
} finally {
    $writer.Dispose()
    $stream.Dispose()
}

$previousRuntime = [Environment]::GetEnvironmentVariable('HAWK_SCOPE_RUNTIME')
try {
    [Environment]::SetEnvironmentVariable('HAWK_SCOPE_RUNTIME', $null)
    Push-Location -LiteralPath $evidencePath
    try {
        $created = Invoke-Hawk @('robot', 'create', '--name', 'Installed acceptance', '--season', '2026')
        $robot = $created.data.robot_id
        $imported = Invoke-Hawk @('import', '--robot', $robot, $fixturePath)
        Assert-Check ($imported.data.status -eq 'imported' -and $imported.data.observations -eq 6) 'Wrong import outcome'
        $sessions = Invoke-Hawk @('catalog', 'sessions', '--robot', $robot)
        Assert-Check ($sessions.data.rows.Count -eq 1) 'Expected one reopened session'
        Assert-Check ($sessions.data.rows[0][2] -eq 'match' -and $sessions.data.rows[0][3] -eq 'PACKAGE-CHECK' -and $sessions.data.rows[0][4] -eq '5') 'Match identity did not survive reopening'
        $schema = Invoke-Hawk @('schema', '--robot', $robot)
        $fields = $schema.data.fields
        Assert-Check ($fields.complete) 'Field discovery was truncated'
        $names = @($fields.columns | ForEach-Object { $_.name })
        $nameIndex = [Array]::IndexOf($names, 'name')
        $columnIndex = [Array]::IndexOf($names, 'column_name')
        $valueField = @($fields.rows | Where-Object { $_[$nameIndex] -eq '/value' })[0]
        $opaqueField = @($fields.rows | Where-Object { $_[$nameIndex] -eq '/opaque' })[0]
        $column = $valueField[$columnIndex]
        $relation = $schema.data.relation
        $values = Invoke-Hawk @('query', '--sql', "SELECT $column FROM $relation WHERE $column IS NOT NULL ORDER BY _hs_source_sequence")
        Assert-Check ($values.data.complete -and $values.data.rows.Count -eq 2) 'Wrong value row count'
        Assert-Check ($values.data.rows[0][0] -is [string] -and $values.data.rows[1][0] -is [string]) 'BIGINT results must use decimal strings'
        Assert-Check ([string]::Equals($values.data.rows[0][0], '9007199254740993', [StringComparison]::Ordinal) -and [string]::Equals($values.data.rows[1][0], '42', [StringComparison]::Ordinal)) 'Integer precision or equal-time observations were lost'
        $opaqueColumn = $opaqueField[$columnIndex]
        $opaque = Invoke-Hawk @('query', '--sql', "SELECT $opaqueColumn FROM $relation WHERE $opaqueColumn IS NOT NULL")
        Assert-Check ($opaque.data.rows[0][0] -ceq 'AP8B') 'Opaque bytes changed'
        $duplicate = Invoke-Hawk @('import', '--robot', $robot, $fixturePath)
        Assert-Check ($duplicate.data.status -eq 'duplicate_skipped') 'Duplicate added data'
        $refused = Invoke-Hawk -Arguments @('query', '--sql', 'DELETE FROM catalog.sources') -ExpectFailure
        Assert-Check ($refused.error.code -eq 'read_only_violation') 'Mutation was not rejected by the shared boundary'
        $sources = Invoke-Hawk @('catalog', 'sources')
        Assert-Check ($sources.data.rows.Count -eq 1) 'Duplicate/mutation changed committed sources'
        $retained = Join-Path $libraryPath "originals/$($imported.data.source_id).wpilog"
        Assert-Check ((Get-FileHash -LiteralPath $fixturePath).Hash -eq (Get-FileHash -LiteralPath $retained).Hash) 'Retained source bytes differ'
        $runtime = Invoke-Hawk @('runtime')
        Assert-Check ($runtime.data.sqlite_version -eq '3.54.1' -and $runtime.data.journal_mode -eq 'wal') 'Wrong packaged SQLite/WAL runtime'
        $evidence = [ordered]@{
            status = 'passed'
            utc = [DateTime]::UtcNow.ToString('o')
            os = [Environment]::OSVersion.VersionString
            architecture = $env:PROCESSOR_ARCHITECTURE
            executable_sha256 = (Get-FileHash -LiteralPath $executable).Hash
            package_directory = $packagePath
            runtime = $runtime.data
            scope = 'Installed CLI with adjacent runtime and synthetic source; host cleanliness, network isolation and native human UI checks are separate evidence.'
        }
        $evidence | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath (Join-Path $evidencePath 'verification.json') -Encoding UTF8
        Write-Output "Installed CLI verification passed. Evidence: $evidencePath"
    } finally {
        Pop-Location
    }
} finally {
    [Environment]::SetEnvironmentVariable('HAWK_SCOPE_RUNTIME', $previousRuntime)
}

#requires -Version 7.0
<#
.SYNOPSIS
Summarize successful timed samples from benchmark-import.ps1 without rerunning imports.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$ResultsPath,
    [string]$OutputPath
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$ResultsPath = [IO.Path]::GetFullPath($ResultsPath)
if (-not $OutputPath) { $OutputPath = Join-Path (Split-Path $ResultsPath -Parent) 'summary.json' }
$OutputPath = [IO.Path]::GetFullPath($OutputPath)
if ($ResultsPath -eq $OutputPath) { throw 'Summary output must differ from input results.' }

function Read-Metric($Object, [string]$Name) {
    if ($null -ne $Object) {
        $property = $Object.PSObject.Properties[$Name]
        if ($null -ne $property) { return $property.Value }
    }
    return $null
}
function Measure-Samples([object[]]$Values, [bool]$HigherIsBetter = $false) {
    $sorted = @($Values | Where-Object { $null -ne $_ } | ForEach-Object {
        $value = [double]$_
        if ([double]::IsNaN($value) -or [double]::IsInfinity($value)) { throw 'Non-finite metric in successful benchmark sample.' }
        $value
    } | Sort-Object)
    if ($sorted.Count -eq 0) { return $null }
    $middle = [int][Math]::Floor($sorted.Count / 2)
    $median = if ($sorted.Count % 2) { $sorted[$middle] } else { ($sorted[$middle - 1] + $sorted[$middle]) / 2 }
    [pscustomobject]@{
        samples = $sorted.Count; median = $median
        worst = $(if ($HigherIsBetter) { $sorted[0] } else { $sorted[-1] })
        minimum = $sorted[0]; maximum = $sorted[-1]
        worst_direction = $(if ($HigherIsBetter) { 'minimum' } else { 'maximum' })
    }
}
$records = @(Get-Content -LiteralPath $ResultsPath | Where-Object { -not [string]::IsNullOrWhiteSpace($_) } | ForEach-Object { $_ | ConvertFrom-Json })
$summary = @(foreach ($group in @($records | Group-Object case, mode, batch_rows, batch_mib, sources)) {
    $valid = @($group.Group | Where-Object {
        -not $_.warmup -and $_.exit_code -eq 0 -and -not $_.timed_out -and -not $_.parse_error -and
        ((Read-Metric $_.result 'exact_check') -eq 'pass' -or (Read-Metric $_.result 'complete') -eq $true)
    })
    $first = $group.Group[0]
    $item = [ordered]@{
        case = $first.case; mode = $first.mode; batch_rows = $first.batch_rows; batch_mib = $first.batch_mib; sources = $first.sources
        samples = $valid.Count; excluded_samples = $group.Count - $valid.Count
        process_wall_seconds = (Measure-Samples @($valid | ForEach-Object { $_.wall_seconds }))
        peak_working_set_bytes = (Measure-Samples @($valid | ForEach-Object { $_.peak_working_set_bytes }))
        timing_scope = 'Process wall includes setup and verification; writer total_seconds is DDL+write+commit only. Application import_elapsed_sum_seconds is the sum of child import intervals, including review in review mode.'
    }
    if ($valid.Count -eq 0) { [pscustomobject]$item; continue }
    $writer = (Read-Metric $valid[0].result 'exact_check') -eq 'pass'
    if ($writer) {
        $metrics = [ordered]@{}
        foreach ($name in @('ddl_seconds', 'write_seconds', 'commit_seconds', 'total_seconds', 'observations_per_second', 'decode_seconds', 'prepopulate_seconds', 'verification_seconds', 'open_seconds', 'projected_query_seconds', 'projected_query_worst_seconds', 'observations', 'fields', 'physical_columns', 'parquet_files', 'parquet_bytes', 'catalog_bytes', 'buffer_arrow_peak_bytes')) {
            $metrics[$name] = Measure-Samples @($valid | ForEach-Object { Read-Metric $_.result $name }) ($name -eq 'observations_per_second')
        }
        $item.writer = $metrics
    } else {
        $perRun = @(foreach ($sample in $valid) {
            $phaseSums = @{}
            $elapsed = 0.0; $review = 0.0
            foreach ($import in $sample.result.imports) {
                $elapsed += $import.elapsed_seconds
                $review += $import.review_seconds
                foreach ($property in $import.phase_seconds.PSObject.Properties) {
                    if (-not $phaseSums.ContainsKey($property.Name)) { $phaseSums[$property.Name] = 0.0 }
                    $phaseSums[$property.Name] += $property.Value
                }
            }
            [pscustomobject]@{ elapsed = $elapsed; review = $review; phases = $phaseSums }
        })
        $phases = [ordered]@{}
        $phaseNames = @($perRun | ForEach-Object { $_.phases.Keys } | Sort-Object -Unique)
        foreach ($name in $phaseNames) {
            # An absent callback phase is not measured; do not invent a zero.
            $phases[$name] = Measure-Samples @($perRun | ForEach-Object { if ($_.phases.ContainsKey($name)) { $_.phases[$name] } })
        }
        $metrics = [ordered]@{
            import_elapsed_sum_seconds = (Measure-Samples @($perRun.elapsed))
            review_sum_seconds = (Measure-Samples @($perRun.review))
            phase_sum_seconds = $phases
            phase_note = 'Per process, sum each named callback interval across its imports, then summarize across processes. Callback phases may mix buffering/writing. Review is already included in import elapsed; do not add it again.'
        }
        foreach ($name in @('setup_seconds', 'snapshot_seconds', 'count_query_seconds')) {
            $metrics[$name] = Measure-Samples @($valid | ForEach-Object { Read-Metric $_.result $name })
        }
        $item.application = $metrics
    }
    [pscustomobject]$item
})
ConvertTo-Json -InputObject $summary -Depth 12 | Set-Content -LiteralPath $OutputPath -Encoding utf8
Write-Output "Benchmark summary: $OutputPath"

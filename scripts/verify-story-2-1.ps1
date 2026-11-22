$ErrorActionPreference = 'Stop'
foreach ($name in @('HAWK_SCOPE_Q5', 'HAWK_SCOPE_PRACTICE')) {
    $fixture = [Environment]::GetEnvironmentVariable($name)
    if (-not $fixture -or -not (Test-Path -LiteralPath $fixture -PathType Leaf)) { throw "$name must name an existing private WPILog fixture" }
}
function Check([scriptblock]$Command) { & $Command; if ($LASTEXITCODE -ne 0) { throw "Verification failed: $Command" } }
Check { cargo fmt --all -- --check }
Check { cargo test --locked --no-default-features }
Check { cargo check --locked --features desktop }
Check { cargo test --locked --features desktop --lib }
Check { cargo test --locked --no-default-features --test integration real_fixtures:: -- --ignored --nocapture }
Write-Output 'Automated Windows verification passed. Human desktop and independent clean-host checks remain separate; Linux/macOS checks are deferred to release preparation.'

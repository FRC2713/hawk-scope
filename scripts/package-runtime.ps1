param([string]$ExistingSqlite)
$ErrorActionPreference = 'Stop'
if ($ExistingSqlite) { python scripts/package_runtime.py --existing-sqlite $ExistingSqlite } else { python scripts/package_runtime.py }
if ($LASTEXITCODE -ne 0) { throw 'Runtime packaging failed' }

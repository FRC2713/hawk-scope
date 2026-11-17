$checks = @(
    @{ Name='recovery-unit-final'; Args=@('test','--locked','--no-default-features','--lib','core::recovery::tests::','--','--test-threads=1','--nocapture') },
    @{ Name='external-recovery-final'; Args=@('test','--locked','--no-default-features','--test','external_recovery','--','--test-threads=1','--nocapture') },
    @{ Name='backup-integration'; Args=@('test','--locked','--no-default-features','--test','backup','--','--test-threads=1','--nocapture') },
    @{ Name='backup-unit'; Args=@('test','--locked','--no-default-features','--lib','core::backup::','--','--test-threads=1','--nocapture') },
    @{ Name='analytical-oracle'; Args=@('test','--locked','--no-default-features','--test','external_analytical','durable_analytical_exact_oracle_origins_bindings_and_regeneration','--','--exact','--test-threads=1','--nocapture') },
    @{ Name='version-diagnostic'; Args=@('test','--locked','--no-default-features','--lib','core::maintenance::runtime_tests::unsupported_and_malformed_schema_refuse_before_mutation','--','--exact','--test-threads=1','--nocapture') },
    @{ Name='regeneration'; Args=@('test','--locked','--no-default-features','--lib','core::import::regenerate::tests::restores_missing_rows_rejects_incompatible_state_and_reconciles_exact_token','--','--exact','--test-threads=1','--nocapture') },
    @{ Name='publication'; Args=@('test','--locked','--no-default-features','--lib','core::publication::tests::','--','--test-threads=1','--nocapture') }
)
foreach ($check in $checks) {
    $testArgs = $check.Args
    $log = Join-Path '_bmad-output/verification/story-3.16' ($check.Name + '.log')
    Write-Output ('START cargo ' + ($testArgs -join ' '))
    & cargo @testArgs 2>&1 | Tee-Object $log
    $result = $LASTEXITCODE
    Write-Output ('FINISH ' + $check.Name + ' exit=' + $result)
    if ($result -ne 0) { exit $result }
}

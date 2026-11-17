# Removal verification

Final source SHA-256: `f2a6937a18c122f39c5c77d0b8acb73250bc06a8f0407b6eadc6f7d8feb75a0c`.

Each named run has `.log` supporting output, `.json` exact command/count/result, and `.source.json` file hashes. `coverage-summary.json` enumerates passing test identities and source runs without counting reruns twice.

## Results

- Desktop: 273 distinct tests passed; two private-fixture tests ignored. Initial failing runs are retained, and every failure has a passing focused correction or unchanged isolated rerun.
- Headless: 138 distinct completed tests passed; remaining broad run stopped at user request. This is partial coverage, not a successful full headless suite.
- Python consumers: 47 passed; Python and skill inputs unchanged afterward.
- `cargo fmt --all -- --check` and `git diff --check`: exit 0 on final sources. These are checks, not test executions.

## Acceptance matrix

| Behavior | Passing evidence |
|---|---|
| Current library/import/query/discovery/history/knowledge | desktop unit and integration logs; readable raw/signal parity, history and knowledge round-trips |
| Historical memory relations refused | desktop-five-fixture-fixes: historical_memory_relations_are_not_synthesized |
| Old metadata refused without mutation | readable_discovery_rejects_old_metadata_without_mutation; repair_rejects_old_metadata_without_mutation; external-old-metadata-fix |
| Current archive restore/regeneration | parquet_types_and_relocation; native_repair_archive_and_managed_regeneration; mixed_formats_regenerate_with_stable_identity_and_cross_process_snapshot |
| Old archives refused without destination publication | restore_rejects_old_archive_versions_without_publication |
| Damaged current publication repair and ownership safety | repair_rolls_back_and_reconciles_uncertain_commit; repair_owned_damage_conflicts_and_unsupported_versions; fresh_validation_failure_refuses_success_and_retries |
| Discovery omits compatibility fields and CLI removes obsolete commands | discovery_has_no_compatibility_fields; cli_help_omits_removed_preparation_and_upgrade_commands; cli-discovery-fix |
| Cancellation and snapshot safety | desktop-timing-isolated plus names-interrupt-fixture-fix; desktop-integration-timing (19/19) |

## Review and evidence reuse

Quick inspection findings were corrected and verified. Baseline reproductions confirm two pre-existing stale test expectations; durable publication fixtures now exercise the actual current contract. Production query semantics, ownership validation and timing assertions were preserved.

The 113 successes in desktop-all-independent remain valid: subsequent query/storage/names edits only repair separate test fixtures. The five repaired unit cases, discovery interrupt test, CLI discovery test and external metadata inspection test each passed their affected reruns. Later edits did not change shared production code or dependencies. Python sources match the 47-test evidence hashes.

The initial desktop-lib run and final headless-integration-independent run were interrupted and are not successful whole-suite evidence. User requested only necessary tests; no remaining redundant broad runs were started.

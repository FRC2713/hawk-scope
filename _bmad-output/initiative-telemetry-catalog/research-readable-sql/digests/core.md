# Core evidence

Fresh-context analyzer; snapshot fe88d30; 10 code/test files read, tests not run. Retrieved 2026-11-16.

- Load-bearing: raw views are sparse observations with six attribution columns and generated f_<field_id> columns, stable raw ordinals. Lazy relation discovery uses parsed SQL AST, not string matching. src/core/query.rs:198-237 (RawRelations) @ fe88d30; src/core/query.rs:340-395 (prepare_raw_views) @ fe88d30.
- Load-bearing: analytical views bind generated fields and mapped signal names/aliases to carried observations with five per-column provenance fields. Same-source carry stays in reset segment; cross-source carry requires same session, trusted alignment, strictly earlier time and bounded overlap. Competing latest origins yield null. src/core/query.rs:400-497 (prepare_analytical_view) @ fe88d30.
- Analytical metadata includes segment, session time, offset, method, uncertainty and residual. Supported decoder/version pairs gate analytical rows. src/core/query.rs:478-496 (prepare_analytical_view) @ fe88d30.
- Load-bearing: SignalInput accepts name, aliases, field_ids and assert_equivalent; mappings are robot-scoped explicit memberships. Save increments revision and modification sequence transactionally. src/core/mappings.rs:7-26 (SignalInput) @ fe88d30; src/core/mappings.rs:279-328 (save_signal) @ fe88d30.
- validate_input rejects reserved prefixes, case-insensitive name/provenance collisions, duplicate fields, foreign ownership, already-mapped fields, type/unit/meaning incompatibility. Missing unit/meaning evidence for multiple fields requires assert_equivalent; explicit conflicts cannot be overridden. src/core/mappings.rs:77-219 (validate_input) @ fe88d30. Durable mapping validation additionally rejects orphan records and malformed IDs/revisions. src/core/mappings.rs:222-258 (validate_mappings) @ fe88d30.
- Discovery names_selection returns exact analytical relation, canonical and alias column names, types, revisions and provenance. src/core/mappings.rs:401-403 (names_selection) @ fe88d30.
- Desktop session_sql uses SELECT * FROM memory.raw.robot_{session.robot} WHERE _hs_session_id={quoted session.id} ORDER BY _hs_source_id,_hs_source_sequence LIMIT 100. field_sql selects source time and generated column AS escaped original field name; source filter, IS NOT NULL, source-sequence order, LIMIT 1000. src/desktop/model.rs:383-398 (field_sql) @ fe88d30.

Existing test query (runtime placeholders, not literal SQL identifiers):

```sql
SELECT replacement,replacement_origin_field_id,
       replacement_origin_sequence,replacement_origin_time_us
FROM memory.analytical.robot_{robot}
WHERE _hs_source_id='{a}'
ORDER BY _hs_source_sequence
```

tests/mappings.rs:86-95 (aliases_follow_latest_binding_reset_and_pinned_mapping) @ fe88d30. Same test verifies held snapshots retain old aliases; fresh snapshots reject removed aliases; mapping removal preserves raw observations. tests/mappings.rs:7-150 (aliases_follow_latest_binding_reset_and_pinned_mapping) @ fe88d30.

Other inspected tests: sparse rows/lazy view creation/held snapshots src/core/query.rs:859-962 (payload_raw_views_are_lazy_and_preserve_sparse_rows_and_held_snapshot) @ fe88d30; nested null payload carry src/core/query.rs:764-788 (analytical_carry_preserves_nested_null_payloads) @ fe88d30; namespace/semantic/ownership/atomic validation tests/mappings.rs:154-284 (evidence_namespace_ownership_and_atomic_validation) @ fe88d30; ambiguous mapped origins tests/alignment.rs:339-374 (overlap_reset_equal_times_and_competing_mapped_origins) @ fe88d30; incompatible robot fields tests/interpretation.rs:255-281 (interpretation_oracle_snapshot_and_recovery) @ fe88d30.

# History and promises

Fresh-context historian with explicit planning-document grant; 13 planning files, 7 followed commits. Snapshot fe88d30; accessed 2026-11-16. Plans establish promises/status, not behavior. No tests run.

- Epic 3 promises multi-session/robot SQL, attribution, equivalent rename mappings, snapshots and safe analytical carry; it does not explicitly require friendly relation names. epic-trusted-analysis.md lines 25-35, under _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/.
- plan-catalog-import-diagnostics.md lines 22,80 excludes analytical/mapping work from that slice, points to 3.1/3.2 and explicitly records robot/session-name SQL as an unfilled refinement gap. Built lines 106,110 refer to diagnostics work.
- interpretation-contract.md lines 7-11 mandates discovered exact identifiers, no identifier construction from display labels, SQL-owned selection; lines 39-40 promise canonical/alias signal names with DuckDB binding. Story 3.1 plan line 69 chooses memory.analytical.robot_<32hex> and f_<id>.
- Epic 3 tickets/tickets.toml lines 19-21 gives 3.2 signal-column mappings, not robot/session naming. delivery-plan/implementation-plan.md lines 58-64,95 lists 3.1 analytical/discovery, 3.2 mappings, 3.3 alignment, 3.5 snapshot safety. Lines 5,95 say 3.1-3.7 built/in review, not done. 3.7 plan lines 20-22,132,149 still require person-performed installed acceptance evidence.
- Bounded gap search: all seven Epic 3 index entries, plans 3.1/3.2/3.5/3.7, interpretation contract, epic, delivery implementation plan, diagnostics plan: no executable requirement resolving robot/session-name SQL. deferred-work.md lines 1-3 contains metadata migration only. Not a claim about all tickets everywhere.

Confirmed diffs/blame (no PR rationale consulted):

- 4d96f6a "Implement telemetry catalog and simplify egui desktop", 2026-11-11: introduced query.rs, model.rs, query_ui.rs, ID raw views and generators. session_sql remains from this commit.
- e7632e1 "feat: query two sessions through one interpretation contract", 2026-11-13: added analytical views/discovery; field generator consumes discovered raw_relation; session generator unchanged.
- 86bcc23 "Add robot-scoped equivalent field mappings and query aliases", 2026-11-13: mappings CRUD/revisions/validation/discovery and analytical alias projection; still ID relation names.
- 01f60c5 "feat: establish evidence-based recording alignment", 2026-11-14: added origin-source/session-time provenance names; no readable relation naming.
- ede54cb "Keep running queries consistent during catalog changes", 2026-11-14: held-snapshot and cancellation/resource safety changes.
- bcc44b9 "feat: reset incompatible development libraries from startup", 2026-11-14: model startup reset handling, generators unchanged.
- baf2360 "Add durable query history and safe desktop and CLI reuse", 2026-11-15: history and save retry/UI, UUID session template unchanged.

Dates: session_sql introduced/last changed 2026-11-11 at 4d96f6a; alias discovery introduced 2026-11-13 at 86bcc23, last changed 2026-11-14 at 01f60c5 for provenance.

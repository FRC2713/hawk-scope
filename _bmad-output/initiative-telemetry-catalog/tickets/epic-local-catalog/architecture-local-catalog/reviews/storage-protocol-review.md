# Storage protocol proposal review

2026-11-10. Fresh-context review of `storage-contract-proposal.md`, LC-1 through LC-10 and `schema-evidence.md`. Proposal review only; no native/runtime validation performed.

Verdict: coherent starting protocol, with two concrete clarifications before handoff. No reason to add a service, heartbeat registry or new product workflow.

## Fix before handoff

1. **High: define generation replacement and current membership.** The schema gives rows a generation ID and says regeneration creates a new generation, but does not specify how old rows cease participating in ordinary raw queries. An implementer can append the replacement and leave both generations visible. State that regeneration atomically replaces that source's current raw membership and commits its publication/source generation metadata in the same transaction. A simple implementation deletes the old current source rows and inserts the replacement in one DuckLake transaction; earlier rows remain accessible only through retained engine snapshots for existing readers. Failed replacement retains the old current rows. Include a no-double-counting assertion after regeneration. Do not require users to add a generation filter to every ordinary query.

2. **High planning clarity: separate design readiness from runtime acceptance.** The final acceptance paragraph currently requires regeneration and full three-platform runtime demonstrations before resolving the storage gate that blocks story 2.1. That can make the prerequisite depend on later stories. Before start, require a reviewed concrete protocol and named tests/fixtures/owners. Run minimum lock/publication/read-only/native validation as completion checks in the tracer, extend contention/lost-ack recovery in 2.2, and run regeneration/backup/maintenance checks in 2.7-2.9 and release verification. A targeted probe blocks protocol selection only if a specific unresolved capability prevents choosing a viable implementation; the review found no need to invent another blanket spike prerequisite. Parent has already identified this correction.

## Preserve during implementation

- The lifecycle-before-writer ordering is consistent. Readers and preparation remain shared; destructive maintenance uses exclusive lifecycle access and defers while busy. Retain explicit in-process coordination and platform lock validation; OS lock-file existence alone is not ownership.
- Lost acknowledgement reconciliation is safe as described only when the old transaction is definitively ended before treating an absent marker as permission to retry. Keep this ordering explicit.
- Clarify that an unreferenced promoted original from an uncommitted operation remains operation-owned staging/recovery material, not a committed retained original eligible for automatic deletion. Automatic cleanup of committed originals remains forbidden under LC-9.
- Stable source identities, full content identity and source field bindings are kept separate; generated names and exact clocks avoid known bigdata schema limitations. Per-robot tables remain a proposal, not production evidence or automatic detection of unannounced semantic changes.
- The relative bigdata handoff link resolves to `C:/Users/wtoth/Src/bigdata/docs/parquet-ducklake-agent-handoff.txt` and exists. The schema evidence link also resolves.

No contradiction found with query-owned source selection, read-only analysis SQL, the one-catalog SQLite-WAL choice, copied-file imports, later cloud scope or existing epic ownership.

Author resolution (2026-11-10): Both findings addressed in storage-contract-proposal.md: regeneration atomically replaces current source rows and publication/binding generation; executable checks are assigned to tracer/concurrency/lifecycle story completion, with reviewed contracts and named test plans required before start. Proposal remains unadopted and no runtime validation is claimed.

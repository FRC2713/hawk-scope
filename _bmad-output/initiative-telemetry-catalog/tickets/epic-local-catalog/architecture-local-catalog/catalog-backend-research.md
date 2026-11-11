# DuckLake catalog backend research

Research date: 2026-11-10. Recommendation only; no catalog, provider, version or process topology is adopted by this report. Existing evidence was inspected; no benchmarks, services, installs or live-data changes were performed.

**Recommend SQLite in WAL mode for the offline first release if avoiding a local background service is the priority. Recommend DuckDB with Quack instead if accepting that service and its current maturity risk is worthwhile to preserve the same catalog engine and connection model into cloud deployment.** Both have relevant positive evidence. Plain embedded DuckDB with independent desktop and CLI connections is not a suitable default when either process can import or edit metadata.

The choice is mainly operational, not about fitting 10 GB. That figure is the initial total uploaded footprint across seasons; larger local storage is allowed. DuckDB executes the analytical queries in all three alternatives. Choosing SQLite for catalog metadata does not turn telemetry analysis into SQLite queries. No existing experiment establishes SQLite-versus-Quack latency superiority.

## Fit to the approved direction

The initiative, parent architecture and local draft require independent offline desktop/CLI operation through shared core rules, read-only user SQL, atomic publication and consistent telemetry/interpretation, stable identities, and later analyst-local cloud queries. SQL selects recordings and fields; this report proposes no independent source selector. Historical experiments inform feasibility rather than adopt architecture. Cloud storage/catalog access and analysis sharing remain required follow-on work.

| Alternative | Offline desktop and CLI | Operational tradeoff | When it wins |
| --- | --- | --- | --- |
| SQLite-WAL DuckLake catalog, direct local clients | Independent processes query locally and serialize catalog writes | No server lifecycle; bounded busy/retry handling and WAL/checkpoint policy needed | Simplest offline installation and independent headless operation |
| Embedded DuckDB catalog, one owner | Works inside one owning process; other processes need an application IPC service or must wait for ownership | A real owner protocol still needs discovery, startup, failure recovery and command routing | Deliberately single-process product, or an already-required core service |
| DuckDB catalog through Quack | Separate clients access one catalog server while querying telemetry locally | Adds a service, protocol/version compatibility, token management and availability dependency | Shared catalog now and easier same-engine cloud promotion later |

DuckDB permits read/write concurrency inside one process; independent processes can directly open its native database concurrently only when all are read-only. A query-only CLI still conflicts with a separate native-catalog writer, so the read-only SQL requirement does not fix this topology. Quack supplies the client/server model. [DuckDB concurrency](https://duckdb.org/docs/2.0/connect/concurrency)

The official DuckLake guide recommends SQLite for multiple local clients, DuckDB for a single local client, and PostgreSQL for remote multiuser catalogs, and documents Quack as a DuckDB catalog server. Quack clients need independent access to data files. Relative paths resolve on the client; use an explicit shared root or object URLs. Its `set_option` changes are not rolled back, and `PRAGMA database_size` currently reports zero through Quack: do not implement storage accounting with that result. [Catalog guide](https://ducklake.select/docs/stable/duckdb/usage/choosing_a_catalog_database)

## What the existing experiments actually establish

**The strongest SQLite evidence is more than a toy query.** The [bigdata handoff](../../../../../../bigdata/docs/parquet-ducklake-agent-handoff.txt) records a frozen real dataset of 899 files, 42,593,328 rows, three robots and 3,919 union-schema columns (line 163). All 15 actual native application trials passed correctness and shutdown (line 47). This was a Rust development host linked to the release DuckDB 2.0.0 shared DLL, not a full application release build (lines 107–113). The earlier debug static host shutdown failure remains a configuration-specific unresolved integration issue; successful Python or release-DLL trials do not certify every build configuration.

The same handoff records default SQLite DELETE journaling blocking commits behind held readers; explicit WAL preserved the old snapshot across six commits and exposed seven afterward (lines 257–263). A synthetic writer plus two readers completed 120 batches of 2,000 rows with complete, monotonic publication. These tests demonstrate useful same-host concurrency, not the native production importer or long-duration durability.

The underlying [catalog topology experiment](../../../../../../bigdata/docs/storage-catalog-topology.txt) passed two concurrent Python writers and schema evolution with both shared and separate SQLite-WAL catalogs. One catalog atomically changed both robots; separate catalogs rejected the second database write and rolled back. This supports evaluating one shared catalog with robot-scoped tables, independently of the catalog engine choice. It does not justify adopting a particular physical table layout from tiny synthetic timing differences.

**Quack has strong positive correctness evidence too.** The [Quack report](../../../architecture-telemetry-catalog/experiments/quack/report.md) records all 11 expected outcomes, final exit zero, and these observed versions: DuckDB 2.0.0, DuckLake `417a9117f5`, Quack `f96420ed46`, httpfs `77392a7207` (lines 3–9). Separate Python clients connected to a separate persistent DuckDB catalog server. Clients executed telemetry queries themselves; Quack served the catalog. No PostgreSQL or Docker service was required.

Its held reader retained old telemetry and interpretation while another client committed; its next transaction saw both changes. Concurrent distinct-source appends committed. An uncommitted killed publisher remained invisible. Both graceful restart and forcibly killed catalog recovery preserved seven committed rows, adjusted sum 1460 and interpretation revision 3; the open transaction's value/revision 777 disappeared (lines 13–27). These are real process and persistence tests, not simulated server behavior.

The limits matter: one Windows host, loopback networking, tiny synthetic data, Moto S3 emulator and disabled data inlining. There is no native Rust release integration, multi-host networking, real R2 authorization, partition testing, soak, power-loss test or lost-commit-response test. The 419 MiB sampled process-tree peak includes the server; it is neither a product memory budget nor a fair comparison to the PostgreSQL experiment's different accounting.

Both the Quack and [PostgreSQL reports](../../../architecture-telemetry-catalog/experiments/multiplayer/report.md) deliberately reproduced the same-source race: two clients checked absence and both published duplicates. The offline reconciliation success was an in-memory model, not built-in replication. Cleanup waited for the held reader to finish, rather than proving automatic remote-reader protection. These caveats must remain acceptance work with either backend.

## Shared correctness work the backend does not remove

1. **Put snapshot-sensitive interpretation in the same publication boundary as telemetry.** Mapping/alignment revisions, source membership and publication markers must be readable consistently. A separate ordinary application database needs an explicit versioned coordination protocol; two database files do not become atomic merely because the same core writes them. Keep unrelated UI state separate if useful, but specify the consistency boundary first.
2. **Serialize logical-source publication and make retries idempotent.** Commit a durable operation/source marker with telemetry; do not rely on an existence check or on DuckLake conflict retries for uniqueness. Use one publication authority or a validated cross-process serialization mechanism. After an ambiguous commit response, inspect the durable operation identity before retrying. Neither tested backend resolves this automatically.
3. **Coordinate retention with readers.** Track query/snapshot leases or use a conservative retention policy plus coordinated maintenance. A local mutex alone cannot protect later remote analysts. Account for crashed clients, expiry and recovery. A metadata transaction is not proof that referenced files may safely be deleted.
4. **Keep the SQL boundary read-only.** Separate user-query capability from core mutation connections. Reject mutating statements and side-effecting operations, including multi-statement escape paths, extension installation and arbitrary file output; verify this with the chosen query binding. A `SELECT` prefix check is insufficient. Catalog credentials alone do not enforce the entire local query boundary.

Quack exposes broad SQL capabilities by default. Authentication and query authorization are separate controls; loopback defaults and a token help but do not replace application authorization. Remote deployment requires a TLS and credential plan. [Quack security](https://duckdb.org/docs/2.0/quack/security)

## Packaging, upgrades and operation

All options must ship a compatible DuckDB/DuckLake bundle for Windows x64, Linux x64 and macOS ARM64 and cold-launch offline without fetching extensions. SQLite adds its extension; Quack adds client/server extension and process lifecycle. Existing Windows evidence does not establish artifact availability, signing, native build time or successful packaging on the other targets. Pin the tested engine and extension revisions as a set; upgrade on a disposable copied lake, validate reopen and recovery, then retain a compatible backup/rollback route.

SQLite is not zero-maintenance. WAL requires local same-host access, allows one writer, can grow behind long readers, and needs busy/recovery handling. Preserve committed WAL content during backup; do not copy only the main database while active. Current SQLite documentation identifies a rare concurrent WAL reset corruption bug, fixed in 3.51.3 or the 3.44.6/3.50.7 backports. Verify the SQLite implementation actually bundled in the selected DuckDB extension; the inspected experiment reports did not record it, so their vulnerability status is **unknown**, not a confirmed failure. [SQLite WAL documentation, including section 11](https://www.sqlite.org/wal.html)

This check is relevant because DuckDB's SQLite extension delegates locking to SQLite and supports concurrent processes. Its documentation also warns about linking multiple SQLite library copies into one application. A system `sqlite3` executable version, or the historical version printed in a documentation example, does not establish the packaged extension's version. Inspect the packaged dependency provenance or query SQLite through that extension during the packaging gate. [SQLite extension](https://duckdb.org/docs/2.0/core_extensions/sqlite)

Quack needs a well-defined first-client startup, one server per catalog, endpoint/token discovery, concurrent-launch arbitration, stale-owner detection, clean shutdown, crash restart and service availability policy. The CLI must be able to start/use it without a GUI. Keep tokens out of logs; use per-user access controls. These are proposed product obligations, not failures observed in the fixture. Prefer the supported Quack protocol over inventing a general SQL IPC protocol if a service topology is selected.

The current official FAQ calls the DuckDB 2.0 implementation polished while still describing Quack as not production-ready, protocol stability as beta, and DuckLake catalog support as experimental. Treat that as an explicit acceptance decision and compatibility risk; successful local experiments do not erase it. [Quack FAQ](https://duckdb.org/quack/faq)

## Promotion to cloud and its limits

**Quack has the clearest same-engine path.** Move a consistent DuckDB catalog and its referenced files to hosted storage, run Quack against the restored catalog, and point clients at the remote endpoint. Telemetry still executes analyst-local. This preserves the catalog engine, but requires hosting, durable catalog storage, backup, TLS/auth, object credentials and network failure handling. It is not merely uploading a database file into an object bucket.

A controlled promotion should:

1. Quiesce writes and maintenance, take a consistent backup, and record its snapshot/application revisions and referenced-file manifest.
2. Transfer all referenced objects and any retained originals required by product policy, preserving or explicitly remapping paths; restore the catalog and its inlined data.
3. Configure remote service and client object access; validate counts, exact integer/timestamp results, interpretation revisions, retained snapshots, publication retry and storage accounting before switching clients.
4. Preserve an offline local lake where required and introduce explicit synchronization/reconciliation. Decide authority and conflict rules per metadata type, durable operation IDs and interrupted-transfer recovery before enabling bidirectional edits.

The official backup guide covers native DuckDB-to-DuckDB and SQLite-to-SQLite catalog backups, PostgreSQL backup, and stopping Quack before native backup. Catalogs may contain inlined data; a catalog-only backup is insufficient for a full lake. It documents `OVERRIDE_DATA_PATH` for relocation. It does **not** demonstrate a supported general SQLite-to-DuckDB catalog conversion. [Backup and recovery guide](https://ducklake.select/docs/stable/duckdb/guides/backups_and_recovery)

**SQLite does not lock the product out of cloud, but introduces a migration gate.** Rehearse cross-backend metadata conversion before promising preservation of history: validate tables, types, constraints, sequences, snapshot history, file references, inlined rows and subsequent writes. Do not infer this from DuckDB-to-DuckLake logical migration documentation or same-backend backup examples. An alternative is application-level republishing into a fresh remote lake, preserving source/entity/operation identities while explicitly accepting new engine snapshot IDs. If exact engine history must survive, that alternative is insufficient. Sharing a live SQLite-WAL file through object storage or a network filesystem is not the proposed remote architecture.

No catalog choice performs offline/cloud merging. Stable application IDs and revision/conflict rules must survive independent lakes; an engine snapshot number alone is not a cross-lake identity. Quack can avoid backend conversion if later selected remotely, but not synchronization work. PostgreSQL remains a remote alternative; choosing local Quack does not mandate it forever.

R2's current free Standard allowance is 10 GB-month per month, with request allowances; it does not include a Quack/catalog host. At this size, catalog hosting may matter more than object capacity. Budget retained originals, derived files, obsolete files retained for snapshots and backups, plus catalog/inlined content wherever hosted. [Cloudflare R2 pricing](https://developers.cloudflare.com/r2/pricing/)

## Minimal decisions and verification before adoption

The next user decision is whether a managed local background process is acceptable in exchange for easier same-engine cloud promotion and current Quack maturity risk. If yes, take **Quack** into the native packaging gate; if no, take **SQLite-WAL**, with verified patched SQLite and a documented future catalog-conversion gate. Do not choose bare embedded DuckDB and defer the multi-process problem until implementation.

Reuse the successful fixtures; only add discriminating checks:

- Package the chosen path on all three targets and cold-launch desktop plus independent CLI offline. For Quack, include competing startup, GUI exit with CLI alive, server kill/reconnect and compatible-version rejection. For SQLite, verify the bundled SQLite fix, WAL activation and bounded lock/checkpoint behavior.
- Exercise the real shared-core publisher: same-source concurrent import, lost commit response, crash/retry, telemetry-plus-interpretation snapshot, stale edits and cleanup with an active reader. Include inlined metadata if production uses it.
- Before cloud follow-on adoption, run one tiny promotion/restore rehearsal on the chosen remote topology and a real two-host object-store path. For SQLite, specifically prove catalog conversion/history preservation or choose and document logical republishing semantics.

No new broad performance tournament is warranted by current evidence. Measure comparable catalog latency only if realistic desktop/CLI contention or cloud round trips fail an agreed user-facing budget. Physical robot table layout, exact retry budgets, source-claim mechanism, retention leases, release artifacts and remote provider remain refinement decisions; atomicity, idempotency, read-only SQL and independent CLI operation are already requirements.

# Quack catalog multiplayer experiment

Executed 2026-11-09. Final process exit **0**; all **11 expected outcomes passed**. This is a catalog substitution of the previous PostgreSQL experiment, with two additional catalog lifecycle checks. Quack is a viable candidate for the small-team architecture based on this bounded run, not an adopted production dependency.

## Setup

Actual separate Python DuckDB clients connect over loopback to a separate DuckDB process hosting the persistent DuckLake catalog through Quack. Clients use a Moto S3 emulator over HTTP for Parquet data. Data inlining is disabled. Same Windows host throughout, tiny synthetic data, no production credentials or paid infrastructure. Quack serves catalog operations; analyst clients execute the data queries.

Versions observed in the final connection: DuckDB 2.0.0, DuckLake `417a9117f5`, Quack `f96420ed46`, httpfs `77392a7207`. Moto/private dependencies are reused from the [PostgreSQL experiment](../multiplayer/report.md). Quack was installed in the existing DuckDB extension cache. No PostgreSQL or Docker service was needed for this run.

## Comparison with PostgreSQL

| Check | Quack result | Comparison |
| --- | --- | --- |
| Data plus interpretation snapshot | PASS: held transaction retained old data and interpretation after another client committed; next query saw both updates | Same tested behavior |
| Concurrent distinct-source append | PASS: both client transactions committed | Same tested behavior |
| Sequential idempotent publication | PASS using stable-source marker in the application transaction | Same tested behavior; not distributed uniqueness |
| Writer killed before commit | PASS: no partial visible publication; retry published once | Same tested behavior |
| Reader retention and cleanup | PASS when application waits for the held reader before expiration/deletion | Same tested policy; no automatic remote reader pinning claim |
| Concurrent same-source race | Both clients observed absence and committed duplicates | Same hazard: application coordination still needed |
| Offline reconciliation model | PASS compatible changes, conflicts and duplicate operation IDs | Same in-memory model, not a Quack/DuckLake replication feature |
| Analysis descriptor/object availability | PASS saved context and checked listed objects | Same limited check; no browser sharing or historical rerun guarantee |
| Conditional object manifest update | PASS stale ETag rejected by Moto | Same emulator primitive, not provider certification |
| Graceful catalog restart | PASS: server exited 0 without forced termination; reconnected clients saw identical committed state | Additional Quack lifecycle check |
| Killed catalog recovery | PASS: committed state survived; open transaction's source and interpretation update disappeared | Additional Quack lifecycle check; no power-loss or lost-commit-response simulation |

Both restart checks preserved `[7 rows, adjusted sum 1460, interpretation revision 3]`. The killed server had an open client transaction inserting value 777 and changing interpretation revision to 777; after reopening the same catalog, the inserted source count was zero and prior committed interpretation remained.

## What changed in the assessment

We now have direct evidence that Quack can replace PostgreSQL for this small remote-catalog correctness fixture while keeping data query execution in the clients. It is reasonable to prefer evaluating Quack for a simpler DuckDB-based deployment. This run supplies no comparative latency, throughput, operator-effort or long-term reliability measurement.

Neither catalog option solved the concurrent duplicate-source race. A single publication authority or a separately validated serialization/idempotency mechanism remains necessary. Offline merge, coordinated retention and analysis handoff also remain application responsibilities.

The current [DuckLake catalog guide](https://ducklake.select/docs/stable/duckdb/usage/choosing_a_catalog_database) documents Quack attachment and shared-data access. The [Quack FAQ](https://www.duckdb.org/quack/faq), accessed 2026-11-09, still labels protocol stability beta and DuckLake catalog support experimental. Passing this fixture does not override that maturity qualification.

## Evidence, corrections and limits

- [Final results](results.json), [process exit](process-exit.json), [server lifecycle](server-lifecycle.jsonl), [verification and harness hash](verification.json), [harness](probe.py), and `run.log` retain evidence.
- `attempt-1-results.json` records failure before tests: the `quack://` attachment form was interpreted as a native path. Switching to the documented `quack:127.0.0.1:19494` form resolved it. `attempt-2-results.json` passed all checks; the final run strengthened graceful-shutdown verification and captured the actual Python exit code through a subprocess launcher, avoiding PowerShell stderr-redirection status ambiguity.
- Final sampled process-tree RSS peak was 439,336,960 bytes (about 419 MiB), including the Quack server. Each client used a 48 MB engine setting and the catalog server 96 MB; these are not process RSS caps. Sampling may miss brief peaks. Private experiment files at completion totaled about 8.1 MiB; reused dependencies are accounted in the earlier experiment. Free space stayed above the 40 GiB floor at measured endpoints.
- Final graceful shutdown completed with server exit 0; the object emulator stopped. A subsequent Windows listener check found neither fixture port (19494, 15009) listening. No recursive cleanup of the previously blocked private runtime was attempted.
- Same-host TCP/HTTP with emulated objects is not real two-host/cloud networking, TLS/IAM validation, network partition handling, complete backup restoration, long-running load, native Rust packaging or cross-platform validation. The descriptor's object list is not an exact logical snapshot export.

For reproduction, use a fresh task directory/catalog and the retained private dependencies from `../multiplayer/runtime`. The harness uses fixed loopback fixture ports, dummy credentials and a task-owned catalog named `metadata-final.duckdb`; it must not be rerun against an existing populated catalog. Preserve the same extension revisions for a controlled comparison. The harness starts/stops its own Quack and object-emulator processes; no external database setup is required.

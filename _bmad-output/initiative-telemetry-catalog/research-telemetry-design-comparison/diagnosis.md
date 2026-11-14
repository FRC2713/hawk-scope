# Telemetry storage and lifecycle diagnosis

Research date: 2026-11-13. Scope: current working trees of Hawk Scope and `../bigdata`, including uncommitted changes. See `source-manifest.json` for fingerprints, `digests/` for three independent investigations and cross-review, and `workload-metadata.json` for read-only catalog evidence. No imports, upgrades, benchmarks, or application-code changes were performed for this investigation.

## Finding

The normal workload exposed design and acceptance failures. We coupled application compatibility to a physical telemetry representation, put the resulting bulk rewrite before library access, repeated validation and setup, and accepted evidence that did not measure the user-visible operation. The latest bulk-conversion fix removes an important multiplicative cost, but does not remove these structural causes.

This is not evidence that telemetry databases are inherently too complicated or that all durability checks should disappear. Atomic publication, retained originals, exact values, and safe cancellation are useful guarantees. The mistake is imposing expensive recovery/conversion work on ordinary operations and treating component tests as evidence of product responsiveness.

## Observed normal workload

Read-only SQLite metadata reports seven sources, 8,742,174 observations, 3,478 field records, and two robots. The two original telemetry tables have 2,308 active data files totaling 679,424,617 bytes. These are application-created storage artifacts, not a reason to classify the input logs as exceptional. Metadata also shows an unfinished upgrade with one checkpoint and a replacement table; this observation does not establish whether an upgrade was running at inspection time.

The file count establishes a normal workload dimension our tests must represent. It does not, by itself, prove which layer created every file or how much latency those files caused. We did not time the live library. Source: `workload-metadata.json`.

## Where the implementation went wrong

1. **One version decision controls both catalog compatibility and telemetry format.** `storage_layout` maps library schema 1 directly to sparse columns and schema 2 to typed payloads. Schema-2 validation also requires a particular storage-layout record. That explains why a library-version transition became a rewrite of telemetry rather than a small metadata migration. This is an application policy, as directly expressed in our code. [Hawk `src/core/storage.rs:11`, `:175`]

2. **The repair became a prerequisite for opening the product.** Desktop reload prepares/upgrades before loading the catalog; ordinary CLI commands also prepare. Upgrade does broad legacy validation, source conversion, exact verification, checkpoints, and final publication. Consequently startup time grows with stored observations. Progress remains at zero completed sources while the first source is processed, and preflight work precedes the source loop. The previous implementation further multiplied conversion and ordered verification by field count. [Hawk `src/desktop.rs:263`; `src/cli.rs:362`; `src/core/upgrade.rs:254`, `:353`, `:393`; `plan-automatic-library-upgrades.md:93`]

3. **Routine operations repeat setup and validation.** Writable `connect` first opens a validated read-only connection and then a separate validated writable attachment. Each attachment creates an in-memory engine, loads extensions, attaches the catalog, checks runtime/WAL, and validates schema. Import has an earlier validated connection as well. Duplicate detection in the core import path occurs after copying, hashing, and preparing the log. WPILog preparation and writing traverse observations separately. These are concrete extra operations; their individual wall-clock contributions remain unmeasured. [Hawk `src/core/storage.rs:81`; `src/core/import.rs:654`, `:1171`, `:1275`]

4. **Compatibility adds costs after fixing physical width.** Current telemetry is a fixed 15-column observation table, which avoids one physical column per signal. But raw compatibility views still generate a CASE column for every registered field, and normal validation checks the ordering/ownership registry. The fixed layout is a useful improvement; preserving the old wide SQL surface is an additional contract with costs that should be justified by actual users and measured queries. [Hawk `src/core/storage.rs:25`, `:56`; `src/core/query.rs:306`]

5. **Validation did not establish readiness for normal use.** The earlier 1,006-field upgrade fixture contained six observations. It exercised width, not populated conversion performance. The newer benchmark measures populated cases, but prints timings without a latency failure threshold. Writer benchmarks, warmed-input application benchmarks, and first-query-on-new-snapshot measurements do not establish cold process startup or responsive cancellation in the GUI. The documented synthetic speedup is useful but cannot stand in for the user's seven-log operation. [Hawk `src/core/upgrade/performance.rs:260`; `examples/import_application_benchmark.rs:82`; `examples/query_application_benchmark.rs:51`; `plan-automatic-library-upgrades.md:93`]

## What the Bigdata comparison changes

| Area | Hawk Scope | Bigdata | Implication |
|---|---|---|---|
| Telemetry representation | Fixed typed-payload observation rows | Wide signal columns, Parquet parts registered into robot tables | Copying Bigdata would reintroduce physical field-width growth. |
| Publication | Batched Arrow appends and source metadata | Batched file registration plus source/part inventory | Existing-file registration is worth evaluating only where it avoids actual rewriting. |
| Metadata lifecycle | Repeated connection/schema validation | Separate application SQLite inventory reconciled from DuckLake | Neither current implementation demonstrates a minimal ordinary-open path. |
| Per-source overhead | Preparation, write, validation and setup | Two full reconciliations after source publication; normalization/verification for some parts | Bigdata carries collection-size-dependent overhead too. |
| Performance acceptance | Several useful harnesses, incomplete enforced end-to-end budgets | Enforced query/startup regression comparisons, but startup excludes earlier bootstrap steps | Borrow executable budgets and representative fixtures, not the claim that either measures the whole experience. |

Bigdata's `reconcile` reads source and part inventories and revisits collection metadata. Its normalization path can rewrite Parquet and compare both directions. Its handoff even records a historical 57-minute registration and subsequent batching fixes; that is historical documentation, not a current benchmark. This supports investigating repeated metadata work rather than assuming Bigdata is a proven fast replacement. [Bigdata `src/ingestion.rs:2284`; `src/lake.rs:390`, `:599`; `src/benchmark/perf.rs:98`, `:370`; `docs/parquet-ducklake-agent-handoff.txt:8`]

## Recommended direction — synthesis, not implemented changes

1. **Separate catalog evolution from telemetry-layout evolution.** Use small transactional metadata migrations independently of a versioned telemetry reader. Preserve access to supported old data. A physical conversion should be explicit maintenance or a deliberate background operation, with a clear cutover, rather than an unavoidable prerequisite for browsing. Supporting old reads has a cost; bound that support instead of building an unlimited format framework.
2. **Give ordinary open a small, measurable contract.** Open the catalog, check supported versions, and load browsing metadata. Do not scan observations or reconcile the entire library merely to show it. Keep deep integrity checking in explicit verification/recovery and at relevant mutation boundaries. Retain inexpensive compatibility checks and checks necessary for safe publication.
3. **Reduce repeated work before adding machinery.** Measure and remove duplicate connection setup; investigate a library-scoped engine with appropriately isolated operation connections. Detect duplicates as soon as source identity is known, before decoding. Update metadata for the changed source, rather than rebuilding collection state. Optimize away repeated passes only where measurement justifies it and correctness remains clear.
4. **Keep the fixed typed layout provisionally.** It already removes physical schema growth with signal count. Do not replace it with Bigdata's wide storage merely to simplify the upgrade. Assess compatibility-view demand and query performance separately. Prefer the existing transactional publication and engine-managed storage mechanisms over additional application manifests or reconciliation layers unless a specific recovery requirement needs them.
5. **Make the normal seven-log workflow the acceptance case.** Use a disposable library/copy, never an unrequested live rewrite. Measure process-to-browsable time, first import, duplicate import, reopen, first useful query, and cancel-to-responsive time. Include populated fields, millions of observations, multiple sources, and the observed file-count range. Enforce explicit time budgets and correctness checks. Keep small unit tests; put representative performance checks in a separate repeatable suite.

The immediate priority is to stop making open imply a full rewrite, then remove measured redundant work. Another migration abstraction or a broad rewrite would increase uncertainty before fixing the product contract.

## Limits

The three code investigations inspected bounded file sets and relevant history. Findings about call multiplicity do not imply a physical disk scan per SQL reference. No comparative throughput, cold-disk latency, or peak-memory claim was established for the current applications. Decoder internals in Bigdata were outside the inspected scope. Proposed simplifications require implementation and end-to-end validation; they are not claims that the current build now meets the user's expectations.

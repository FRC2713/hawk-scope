# Direct DuckLake access: feasibility and delivery contract

Planning decision, 2026-11-16. No code changes, runtime experiments, library access or migration were performed for this assessment. This is the source for initiative R33 / Epic 3 R8.

## Scope

User request: make Hawk Scope's readable raw and analytical views available to external DuckDB clients attaching directly to the DuckLake library, without Hawk Scope registration code; check feasibility and the full lifecycle, update plans and scheduled stories, preserve completed work, and do not implement or migrate the user's library.

Deliver local read-only access using ordinary compatible DuckDB plus DuckLake/SQLite extensions. Hawk Scope may generate and publish definitions during authorized writes; external readers need no Hawk Scope process, library, UDF, macro registration, bootstrap DDL or discovery RPC. Extension loading and ATTACH are normal client setup, not application registration. Cloud catalogs, network filesystems, third-party writers, secure views, general migrations and arbitrary engine/version support are excluded.

## Feasibility and evidence

**Feasible in principle, not verified against the shipped runtime.** DuckLake documents persistent SQL views and transactional catalog/data snapshots. Current analytical computation is generated native SQL, so there is no identified application UDF barrier. Exact stored-view dependencies, alias resolution, transactional replacement, read-only SQLite attachment and long-lived reader behavior remain executable gates in 3.13. No successful probe or performance result is claimed here.

Inspected source baseline: `9f4f6bbb543eb812f4f50bb10bec7eee83b86609`, with pre-existing Story 3.9 changes in query/names/CLI tests and untracked evidence. The ticket board reports 3.8 built/review, 3.9 in progress, 3.10–3.12 backlog; 3.7 retains separate human acceptance and Epic 5 remains done. Those existing plans and statuses are preserved.

| Evidence | Implication |
|---|---|
| `src/core/query.rs`, Snapshot creation and ensure_*_view functions | raw, analytical, observations and signals are created under `memory`; lazy registration and a Hawk Scope connection are currently required. Durable naming is not durable view publication. |
| `src/core/names.rs`, upgrade_names / query-name edits | Metadata schema 8 persists keys, aliases and reservations. Reuse these identities; do not allocate a second public naming system. |
| `src/core/query.rs`, analytical SQL generation | Typed payloads, windows, lateral joins, structs, continuity and mapping logic must survive persistent binding; current bodies reference `memory` and `lake`, and embed field/mapping lists and decoder literals. Copying the DDL unchanged is insufficient. |
| `src/core/import.rs`, `mappings.rs`, `alignment.rs`, `alignment_candidates.rs`, `import/regenerate.rs` | Publication hooks must cover each transactional mutation, not just import and startup. |
| `src/core/maintenance.rs`, `storage.rs` reset; `query.rs` reader lock | Expiring all previous snapshots and cleanup_all currently rely on a cooperative lifecycle lock. Direct clients never acquire it. The current reclamation/reset safety argument does not cover external readers. |
| `src/core/backup.rs`; `docs/catalog-handoff.md` backup contract | Archives enumerate base tables and restore them into staging. Stored views require explicit archive/version coverage or deterministic reconstruction before restored-library publication. |
| `docs/runtime-baseline.md`; Cargo.toml; storage attach/version checks | Baseline is DuckDB 2.0.0 (crate 1.20000.1), DuckLake build 417a9117f5, patched SQLite 3.54.1/WAL. The documented stock SQLite build lacks the accepted WAL fix. Do not promise arbitrary latest clients or treat application metadata version as DuckLake format version. |

Official sources checked 2026-11-16: [stored views](https://ducklake.select/docs/stable/duckdb/advanced_features/views), [view metadata](https://ducklake.select/docs/stable/specification/tables/ducklake_view), [transactions](https://ducklake.select/docs/stable/duckdb/advanced_features/transactions), [connecting](https://ducklake.select/docs/stable/duckdb/usage/connecting), [catalog concurrency](https://www.ducklake.select/docs/stable/duckdb/usage/choosing_a_catalog_database), and [file cleanup](https://ducklake.select/docs/stable/duckdb/maintenance/cleanup_of_files). These moving stable docs describe 1.1 features, not proof for the pinned build. In particular current documentation describes attachment-alias portability, while cleanup explicitly depends on readers no longer needing old files. Verify both against supported binaries.

## Public interface and dependencies

Persist `observations.<robot_key>` and `signals.<robot_key>` inside the DuckLake catalog, with their complete dependency closure. Use existing readable columns and immutable keys, aliases and interpretation semantics. Dependencies must be catalog-local durable tables/views and native functions; no `memory`, temporary objects, caller-specific search path, external file path literals or application-only functions. Reuse SQL generation and semantic oracles instead of maintaining a divergent analytical engine. Legacy application relations and SELECT * shapes remain supported.

Publish SQL-readable discovery alongside views: exact relation/column names and types, stable keys and labels, raw versus analytical meaning, field/source bindings, aliases, time units, null/continuity/alignment limits, provenance access and public contract/generator version. System catalog introspection must enumerate the views and columns; semantic discovery must not require CLI JSON. New metadata relation spellings are settled in 3.13 and reused everywhere.

Prove attachment under two distinct caller aliases in fresh processes; queries use `<attached_catalog>.observations.<robot_key>` or USE plus schema-qualified names. Audit dependency SQL for accidental catalog captures, including schema/catalog name collisions. If the pinned runtime cannot support this, record the failing SQL and select a tested runtime change before downstream publication; do not silently impose the application's `lake` alias. The attach guide must state supported aliases/collisions precisely.

3.13 supplies a tested read-only recipe with explicit SQLite prefix, existing catalog path, data-location behavior and compatible preinstalled extensions. Disable automatic DuckLake migration and accidental creation. Verify no catalog/schema change on attachment, wrong path failure and offline reopen. Record native engine/extension hashes, SQLite source and WAL compatibility; a generic INSTALL command is not sufficient evidence. External clients are responsible for their own query limits/cancellation/history. Read-only attachment is the supported usage contract, not an access-control boundary against someone who can modify local files. External reads do not automatically create Hawk Scope history or reports.

## Publication and update lifecycle

Publish metadata, telemetry membership, naming, dependent view definitions, SQL discovery and a public contract/generator marker in the same DuckLake transaction. All dependencies are usable at commit. No post-commit background refresh may expose successful but stale or partial views. If a mutation needs no DDL because its values are joined dynamically, prove that property rather than rebuilding everything. Generate only affected robot definitions; keep unrelated bindings stable.

The first durable publication in 3.13 establishes a format marker that incompatible old Hawk Scope writers reject; do not defer this first-write protection to 3.16. Story 3.16 extends that version contract to existing-library upgrades and archives. Intermediate stories use disposable libraries and are not an external-support release.

| Trigger | Required outcome | Owner |
|---|---|---|
| New library / empty robot / first import | Valid empty discovery and typed metadata-only views or a documented no-fields state; first field and telemetry appear together | 3.13 |
| Additional files, sessions, robots, new fields/types or unsupported signals | New rows and supported columns become discoverable atomically; preserve old columns, null behavior and exact source identity | 3.13 raw, 3.14 analytical |
| Display or query-name edits | Labels update without changing keys; retained relation/column aliases resolve directly; reservations never retarget | 3.13 raw, 3.14 analytical |
| Mapping create/edit/remove | Recompute affected canonical columns and aliases without stale mapping semantics or changed unrelated identities; deliberate removal follows existing removal behavior | 3.14 |
| Automatic alignment or candidate apply | New offsets/evidence and analytical meaning commit together; reject stale candidates; preview is read-only | 3.14 |
| Regeneration / supported logical removal | Replacement membership and definitions commit together; retired bindings follow explicit deleted-target behavior; old reader files remain | 3.14 integration, 3.16 recovery |
| Application generator or public schema change | Explicit versioned upgrade, validated dependency graph and compatibility behavior before publication | 3.16 |

Two Hawk Scope publishers retain the existing writer serialization and stale-edit checks. Native conflict retries must not replay stale generated definitions: rebuild against a fresh snapshot or report a bounded retryable conflict. Failure, cancellation, disk exhaustion, process termination or uncertain COMMIT yields either the old complete publication or the new complete publication. Reconcile the publication marker, definitions and authoritative metadata together before reporting success; source existence alone is insufficient. This is process-failure acceptance, not proof of physical power-loss durability.

## Concurrency and maintenance

One native read transaction sees one starting view of definitions, naming, schema, mappings, alignment and telemetry. A new transaction sees completed commits. Autocommit statements can observe different snapshots; document BEGIN/COMMIT for multi-query analysis. Verify held and prepared statements across replacement, explicit rollback/cancel/disconnect, repeated reads and a fresh transaction in the same connection as well as a new process. Never claim a reconnect is unnecessary until measured against the supported runtime.

**Planning safety policy:** once direct access is enabled, automatic destructive reclamation must fail closed when external-reader safety cannot be established. Hawk Scope's lifecycle.lock is not evidence that no external readers exist. Disable automatic expiration/deletion of potentially referenced snapshots and files, including cleanup_all and analogous orphan/compaction cleanup paths, until a native mechanism is proven to cover unregistered readers. An elapsed retention window alone cannot protect arbitrarily long transactions. Report retained storage honestly; no invented bounded disk guarantee.

Reset, destructive cleanup, replacement of a live library directory and incompatible upgrades require an offline maintenance procedure with all external clients closed; app locks alone must never authorize them. 3.15 must implement a guard and clear operator instructions, or conservatively refuse the operation where quiescence cannot be established. Do not add mandatory Hawk Scope leases to ordinary external queries. Backups and restores into a new directory remain possible without deleting reader inputs. Logical changes may publish new snapshots while retaining old files. External writers remain unsupported.

## Upgrades, restore and repair

Distinguish application metadata schema, typed payload layout, public SQL contract/generator, archive format and DuckLake metadata format. Pin a compatible matrix in 3.13; 3.16 records any version increments and supported source versions before migration work. Queries and discovery never upgrade implicitly. An explicit publisher upgrade backfills existing libraries and validates views in a fresh connection before success; retry after interruption is idempotent. Old Hawk Scope writers must reject the new format instead of publishing without refreshing views. External DuckDB cannot be assumed to enforce Hawk Scope's version check: provide readable contract metadata and a documented compatibility preflight, and test actual native failures for unsupported engine features.

Prefer deterministic reconstruction from authoritative tables and a versioned generator during restore, unless executable evidence selects archiving definitions. Whichever is selected, update the archive contract, include all required durable naming/interpretation/version records and validate every dependency in private staging before atomic destination publication. Verify existing supported archives, round-trip keys/aliases/reservations, moved data roots and regeneration with original external log paths absent. Never publish a restored library whose views depend on the source path or application memory connection.

Missing, stale or incompatible definitions are diagnostic failures, not empty successful results. Provide an explicit idempotent repair operation through the normal writer transaction; it validates ownership/version and preserves unrelated user schemas. Do not overwrite an unrecognized object occupying a public name. Failed repair leaves the prior valid publication intact or clearly unavailable; it must not claim repaired status. Test schema/definition damage, interrupted upgrade/restore/repair and retry. Recovery tools must diagnose unsupported versions without mutating them.

## Acceptance and scheduling

Keep completed/built stories and active 3.9 unchanged. The single shared-code lane becomes **3.9 → 3.13 → 3.14 → 3.15 → 3.16 → 3.10 → 3.11 → 3.12**. No external-support release or client-facing rollout occurs before lifecycle/upgrade acceptance. 3.13 is the fresh-client raw tracer and earliest runtime feasibility gate; 3.14 adds analytical parity and mutation coverage; 3.15 closes the unregistered-reader safety gap; 3.16 closes existing-library, archive and recovery gaps. 3.10 integrates discovery/docs/consumers, 3.11 remains cleanup only, and 3.12 retains installed human and both-agent acceptance plus independent external attachment. No new epic is needed: these changes share the existing query/publication implementation and one release outcome.

Use tiny disposable fixtures and independent exact-row manifests, never the user's library. Fresh external processes must not import Hawk Scope code or call its registration APIs. Compare raw/analytical values, types, exact integers/lists, nulls, multiplicity, aliases, origins, robot isolation, equal-time ordering, reset/unknown-alignment boundaries and predecessor carry under time filtering. Test rollback and fault boundaries, two writers and held external readers during imports, mapping/name/alignment edits, regeneration and maintenance. Measure publication/DDL cost and fresh-client bind/query cost separately for one/many sessions, wide schemas and many robots; previous lazy-registration timings do not prove durable-publication cost. Record commands, source/runtime/fixture identity, executed counts and output. One Cargo coordinator; isolate timing-sensitive cancellation checks. Windows is development acceptance; Linux/macOS remain release preparation.

Preserve all six existing per-value origin fields and the implemented ambiguity rules. Cross-source carry remains strictly earlier and bounded by established evidence; manual/correlation corrections do not themselves establish cross-source continuity. Do not simplify these rules when converting SQL generation to durable definitions.

Architecture reconciliation: AD-6 and LC-9 safety still bind, but app-only reader tracking is insufficient for R33. The earlier query-local-view delivery assumption is superseded only for the new increment. Preserve adopted architecture/UX and interpretation companions; a later bmad-architecture reconciliation may document the implemented mechanism. No data or semantics are migrated by this plan.

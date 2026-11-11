---
name: Hawk Scope local catalog
type: architecture-spine
purpose: build-substrate
altitude: epic
paradigm: Shared application core with interface adapters
scope: Epic 2 storage, publication, raw-query, CLI and platform contracts
status: draft
created: 2026-11-10
updated: 2026-11-11
binds: [R1, R2, R3, R5, R7, R9, R10, R11, R15, R16, R18, R20, R21, R25, R28, R29, R30]
sources:
  - ../epic-local-catalog.md
  - ../../../initiative-telemetry-catalog.md
  - ../../../architecture-telemetry-catalog/architecture-telemetry-catalog.md
  - ../../../architecture-telemetry-catalog/storage-review-synthesis.md
  - ../../../architecture-telemetry-catalog/experiments/source-selection/report.md
  - catalog-backend-research.md
  - .memlog.md
---

# Architecture Spine — Local catalog

## Design Paradigm

Inherit the shared application core and interface adapters from the parent spine. DuckLake with a local SQLite-WAL catalog is selected under amended parent AD-9. This draft continues refinement of its integration contracts.

The 2026-11-11 desktop correction uses the current [Catalog/SQL UX](../../../ux-telemetry-catalog/EXPERIENCE.md), not the archived IDE shell. Adapter simplification leaves LC-1 through LC-10, library data and core/CLI behavior unchanged. Later import/lifecycle capabilities remain scoped by their stories.

## Inherited Invariants

The parent architecture remains authoritative. Its decision identifiers retain their original meaning.

| Inherited | Binds here |
| --- | --- |
| AD-1 | Shared desktop/CLI core; offline operation; GUI-free core builds. |
| AD-2 | Robot-scoped identities and field interpretation; practice metadata preserves identity. |
| AD-3 | Retained originals, provenance, grouping, duplicate handling and completed-file publication. |
| AD-4 | Preserve clocks and recording boundaries for later alignment; grouping does not synchronize. |
| AD-5 | Raw observations remain queryable; later analytical views retain sample-driven semantics. |
| AD-6 | Publication and cleanup preserve each running query's starting inputs. |
| AD-7 | Persistence must accommodate later sourced knowledge, separate from saved analyses. |
| AD-8 | Stable identities/change tracking; offline first release and required cloud follow-on. |
| AD-9 | DuckLake with local SQLite-WAL selected; metadata/publication contracts and production validation remain gated. No multi-backend abstraction required. |
| AD-10 | Later analysis adapters consume shared interpretation semantics. |
| AD-11 | Later saved analyses, working copies and execution records remain distinct. |
| AD-12 | Shared mutations preserve committed state on failure or conflict. |

## Invariants & Rules

### LC-1 — SQL owns data selection [ADOPTED]

- **Binds:** Raw-query and later analytical interfaces across desktop, CLI and agents.
- **Prevents:** An additional source-selection setting or hidden filter changing the meaning of the SQL.
- **Rule:** The query itself selects participating data through its relations, predicates and joins. Expose recording/source provenance for querying; require no separate source-selection setting or mandatory selection step. Catalog selection may prefill editable SQL under parent AD-2. Epic 3 defines analytical view sampling semantics without adding an independent selection layer.

### LC-2 — Analysis SQL is read-only [ADOPTED]

- **Binds:** Desktop, CLI and agent query entry points.
- **Prevents:** SQL bypassing shared mutation validation, publication and conflict handling.
- **Rule:** Analysis SQL must not modify managed telemetry, catalog/schema or application metadata. Persistent imports, mapping/alignment edits and other saves use shared application operations. Enforce the read-only boundary in the shared query service, including indirect mutation paths; interface conventions alone are insufficient. Verify rejected writes leave committed state unchanged and ordinary analytical reads still work.

### LC-3 — Local DuckLake catalog uses SQLite-WAL [ADOPTED]

- **Binds:** Local persistence, desktop/CLI catalog access and packaging.
- **Prevents:** Independent catalog-engine choices or a required local Quack service for catalog sharing.
- **Rule:** Use SQLite in WAL mode for the local DuckLake catalog, with desktop and CLI accessing it through the shared core. Verify WAL is active on that catalog and the packaged SQLite implementation includes the documented WAL-reset fix. Define bounded write-contention handling and checkpoint behavior; verify held-query consistency, crash recovery and offline launch on Windows during development, and on Linux/macOS during release preparation. Missing Linux/macOS evidence is not a story or epic handoff gate. Logical-source uniqueness and active-reader file retention remain application responsibilities. This does not select the placement of every application record or physical robot table layout. The remote catalog and its promotion/reconciliation design remain epic 6 decisions.

### LC-4 — Telemetry and interpretation share a transaction boundary [ADOPTED]

- **Binds:** Import/publication, mapping/alignment mutations and all query consumers.
- **Prevents:** Queries combining telemetry and interpretation from different committed versions.
- **Rule:** Store telemetry, mappings, alignment and publication records within the same DuckLake transaction boundary. Publish related changes atomically; each query reads these records from one consistent starting snapshot. Retained original log bytes remain application-managed files; staging, durability and recovery must ensure no successful publication references an incomplete retained source. Concurrent logical-source uniqueness and reader-safe file cleanup still require application coordination. Placement of knowledge, saved analyses, history and transient UI preferences is governed by LC-7.

### LC-5 — Import preparation is concurrent; publication is serialized [ADOPTED]

- **Binds:** Every local import publisher, including desktop and CLI processes.
- **Prevents:** Concurrent imports both observing a source as absent and publishing duplicate telemetry.
- **Rule:** Allow preparation outside the publication critical section. Serialize final duplicate checking and publication per local catalog across processes, from checking fresh committed state through commit or rollback. A same-robot content duplicate discovered there is skipped under LC-10; a cross-robot content match requires explicit resolution. Publish completed files individually, preserving batch partial-success behavior. Queries remain usable and retain their starting snapshots. Recover uncertain commit outcomes using durable source/operation identities before retrying. No background service is required by this policy. Validate simultaneous same-source imports, interrupted publication/retry and held readers; select the cross-process primitive and bounded wait behavior during implementation refinement.

### LC-6 — One local catalog spans robots and seasons [ADOPTED]

- **Binds:** Local storage organization, import, discovery and query binding.
- **Prevents:** Separate per-robot or per-season catalogs fragmenting the library and its publication boundary.
- **Rule:** Use one local DuckLake catalog for all robots and seasons in the local library. Preserve explicit, season-specific robot identity and robot-scoped field interpretation under AD-2. Sharing a catalog does not merge incompatible signal identities or types. SQL explicitly selects data and compatible cross-robot comparisons under LC-1; no hidden robot filter is introduced. Physical table/schema layout remains an implementation decision. Verify same-named incompatible signals remain isolated and explicit cross-season queries retain robot/session attribution.

### LC-7 — Durable library records live in DuckLake [ADOPTED]

- **Binds:** Knowledge, saved-analysis and execution-history persistence; desktop/CLI shared operations.
- **Prevents:** Durable library records being fragmented across independently chosen stores.
- **Rule:** Store knowledge, saved SQL/chart analyses and query execution history as application tables in the same local DuckLake catalog as telemetry and interpretation. These are application records accessed through DuckLake, not direct edits to its internal SQLite catalog tables. Store transient UI preferences separately. Preserve distinct knowledge, saved-analysis, working-copy and execution semantics under AD-7 and AD-11; sharing storage does not make a query execution save its working analysis. All persistent writes use shared core operations under LC-2 and AD-12. Verify durable records survive reopen and are discoverable consistently through their desktop/CLI interfaces. Table schemas, operation-specific transaction boundaries and backup/restore mechanics remain implementation contracts; cloud promotion and reconciliation remain follow-on work. Feature delivery stays with the owning analysis and knowledge epics.

### LC-8 — Backups preserve originals and durable library records [ADOPTED]

- **Binds:** Backup/restore, regeneration and storage lifecycle; later durable-record features.
- **Prevents:** A restore recovering telemetry while losing interpretation or saved work, or relying on unavailable external source paths.
- **Rule:** Backup scope includes retained original log bytes and all durable library records: robot/session/source identities and provenance, publication records, mappings, alignment, knowledge, saved SQL/chart analyses and query execution history. Preserve their associations at a consistent recovery point. Derived telemetry may be omitted when the restore workflow can regenerate it from the backed-up originals without losing identity or interpretation. Such a backup must be a valid recoverable representation, not a catalog with required referenced files simply removed. Transient UI preferences are outside the required scope. Verify restoration into a separate library with external originals unavailable, regeneration, and preservation of durable records and their relationships. Execution history does not imply retained query results or reproducible historical snapshots under AD-11. Backup format, consistency mechanism, scheduling, destination and regeneration-version compatibility remain implementation/refinement decisions. Epic 2 establishes the lifecycle contract; later epics extend restore verification for their durable entities.

### LC-9 — Originals require explicit deletion; automatic cleanup is limited [ADOPTED]

- **Binds:** Retained-source lifecycle, maintenance, recovery and disk-pressure handling.
- **Prevents:** Automatic retention or cleanup discarding original evidence or breaking in-flight work.
- **Rule:** Retain managed originals until explicitly deleted through a shared application operation. Age, season changes and disk pressure do not authorize automatic original deletion. Limit automatic cleanup to abandoned temporary files and obsolete derived files that are no longer required by committed state or any running query. Establish abandonment and absence of live references across desktop/CLI processes before reclaiming files; elapsed time alone is not proof. Protect active import, regeneration and backup work as well. Automatic cleanup does not delete durable library records. When safety cannot be established, defer reclamation. Verify cleanup with held readers and active publishers, interrupted-operation recovery and disk exhaustion while preserving committed imports. Explicit deletion semantics, cross-process tracking and cleanup scheduling remain implementation/refinement decisions; external originals remain untouched under AD-3.

### LC-10 — Duplicate identity uses content within robot scope [ADOPTED]

- **Binds:** Import review, duplicate checking and publication across desktop/CLI.
- **Prevents:** Renamed or relocated files creating duplicate telemetry, or duplicate handling silently changing robot assignment.
- **Rule:** Identical original file contents already imported under the same robot are duplicates and are skipped, regardless of filename or folder. Identical contents found under another robot require an explicit choice before publication; do not silently skip, reassign or import them under the new robot. A noninteractive caller without that choice receives an actionable unresolved-choice outcome. Recheck both same-robot duplicates and cross-robot matches against fresh committed state inside LC-5 publication serialization. If a new cross-robot match invalidates the reviewed plan, leave that file unpublished and return for resolution without holding the publication lock during user interaction. Preserve existing robot assignments and provenance. Verify renamed/relocated duplicates, same-name files with different contents, cross-robot matches and simultaneous imports. Content fingerprint encoding, physical byte sharing and the exact cross-robot resolution choices remain refinement decisions; this policy does not itself authorize moving existing records.

## Delivery Constraints

- Import assumes files copied from another machine, typically after recording. No special live-recording detection, stability waiting or changing-file deferral workflow is required. Decode the supplied bytes according to the format rules, including supported abrupt-power-loss endings; absence of a clean recording shutdown is not by itself an import failure. Ordinary read/decode failures and atomic completed-import publication still apply. Completed import means successful processing/publication of the supplied file, not proof that the recorder shut down cleanly.

- Supported release targets: Windows x64, Linux x64 and Apple Silicon macOS. Incremental development acceptance runs on Windows only; Linux/macOS builds, native journeys and packaging checks are deferred to release preparation per the initiative policy dated 2026-11-11.
- Several seasons of telemetry; approximately 10 GB total uploaded cloud storage is the initial planning target. Local retained originals, derived telemetry and temporary files may require more space.
- The implementation contract is the only requested deliverable for this architecture run.

## Storage contract under refinement

[Storage contract proposal](storage-contract-proposal.md) records the concrete schema seed and publication/reader protocol being reviewed. It proposes per-robot typed tables, stable application identities, serialized core mutations and a shared-lifecycle/exclusive-maintenance lock scheme. These engineering choices are not yet adopted LC rules; the proposal identifies verification and remaining query/platform gates. Existing LC-1 through LC-10 remain authoritative.

[Raw-query and CLI contract proposal](query-cli-contract-proposal.md) extends the engineering draft with discoverable raw relations, exact typed results, query capability enforcement and shared command outcomes. Single-statement execution and concrete wire shapes remain proposed; native enforcement and platform budgets require validation. Whether to restrict external reads is deferred, not implied by read-only authority. The simplification reviews below remove redundant row metadata and generic operation machinery without changing adopted SQL-owned selection or read-only authority.

Independent reviews: [schema and provenance](reviews/simplification-schema.md), [publication and recovery](reviews/simplification-protocol.md), and [query/CLI results](reviews/simplification-query.md). They include primary-source research and evidence from `../bigdata`; experimental success is evidence, not production adoption.

## Deferred

| Decision | Resolve before |
| --- | --- |
| Physical table/schema layout, publication mechanism and reader retention | Production persistence and opening tracer; LC-3 settles the catalog engine, LC-4 atomicity, LC-5 import publication serialization, LC-6 one catalog across robots/seasons and LC-7 durable-record placement. |
| Raw-query shape, read-only enforcement and structured CLI errors | Opening query/CLI implementation; LC-1 and LC-2 settle selection and mutation authority, and analytical extensions belong to epic 3. |
| Shared identity, revision, retry and change-tracking representation | First persistent mutations. |
| Minimum OS versions, dependency pins, build hosts, fixtures and budgets | Platform implementation and release verification. |
| Archive layout, regeneration, cleanup mechanism, explicit deletion semantics, backup/restore mechanism, upgrade and diagnostics policy | Epic 2 implementation and delivery checks that depend on them; LC-8 settles backup scope and restore verification; LC-9 settles retention and automatic cleanup eligibility. |
| Cloud publication contents/provider and browser handoff | Required follow-on epics 6 and 7; not adopted by the 10 GB target. |

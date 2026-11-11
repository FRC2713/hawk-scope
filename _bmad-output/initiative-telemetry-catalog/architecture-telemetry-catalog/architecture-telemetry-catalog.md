---
name: Hawk Scope telemetry catalog
type: architecture-spine
purpose: build-substrate
altitude: initiative
paradigm: Shared application core with interface adapters
scope: Offline telemetry catalog, query semantics, agent knowledge and later collaboration boundaries
status: final
created: 2026-11-06
updated: 2026-11-11
binds: [R1, R2, R3, R4, R5, R6, R7, R8, R9, R10, R11, R12, R13, R14, R15, R16, R17, R18, R19, R20, R21, R22, R23, R24, R25, R26, R27, R28, R29, R30]
sources:
  - ../initiative-telemetry-catalog.md
  - ../adr-use-egui/adr-use-egui.md
  - ../research-telemetry-storage/research-telemetry-storage.md
  - ../../../../bigdata/docs/parquet-ducklake-agent-handoff.txt
  - ../ux-telemetry-catalog/DESIGN.md
  - ../ux-telemetry-catalog/EXPERIENCE.md
  - .memlog.md
---

# Architecture Spine — Hawk Scope

## Design Paradigm

Shared application core with interface adapters. Desktop and headless CLI invoke the same application rules. Import, catalog, field mapping, alignment, knowledge, saved-analysis, history and query services belong to the core; presentation belongs to the interfaces. DuckLake is the selected starting backend; integration contracts and production validation remain gated.

Presentation update, 2026-11-11: the current [UX spines](../ux-telemetry-catalog/ux-telemetry-catalog.md) replace the former IDE shell with fixed Catalog/SQL views, a single temporary SQL buffer and contextual nonmodal import. Use standard egui components directly. This changes adapter composition, not AD-1 through AD-12, persisted records or shared CLI/query behavior. Charts, saved analyses/history, mappings/alignment and knowledge remain in their owning later stories; the [deferred UX register](../ux-telemetry-catalog/deferred-scope.md) preserves their behavioral requirements without requiring their old navigation now. Windows development verification and release-preparation Linux/macOS verification remain the platform policy.

## Invariants & Rules

### AD-1 — One offline application core [ADOPTED]

- **Binds:** All features; R3–R6, R10–R12, R18.
- **Prevents:** Desktop and agents implementing different semantics or requiring the GUI/cloud to operate.
- **Rule:** Desktop and CLI use shared core operations for import, discovery, mapping, alignment, practice metadata, knowledge, saved analyses, history and queries. Core builds exclude GUI dependencies. Local import and analysis work offline. First-release natural-language analysis uses external Claude Code and Codex skills through the CLI.

Arrows show permitted dependencies, not process placement. The core never depends on presentation or an agent runtime.

```mermaid
flowchart TD
    Agents[External Claude Code and Codex skills] --> CLI[Headless CLI]
    Desktop[egui desktop and basic charts] --> Core[Shared application core]
    CLI --> Core
    Core --> Storage[Local persistence and query implementation]
    Core --> Decoders[WPILog / Hoot / REVLOG v2 decoders]
```

### AD-2 — Robot identity defines interpretation scope [ADOPTED]

- **Binds:** R2, R4, R7, R8, R25; knowledge applicability.
- **Prevents:** Team numbers, identical signal names or a new season silently sharing signal meaning.
- **Rule:** Users create and select named, season-specific robot identities; team number is metadata. Practice machines or substantially different configurations may have separate identities within a season. Import defaults to the newest created robot. Schema groups, field identities, descriptions and rename resolution are robot-scoped. Renames preserve identity only when meaning, unit and type are unchanged. Query binding preserves each robot's field types. Cross-robot comparisons explicitly select compatible corresponding signals and retain robot/session attribution. Practice-only names and tags are mutable session metadata, never replacement identity or source provenance. Desktop selection may prefill editable SQL filters; it is not a catalog access boundary.

For the selected DuckLake backend, use native field identity/schema evolution where applicable and store robot-scoped mapping metadata alongside telemetry. Hawk Scope still validates signal equivalence and owns source-name resolution, alignment and analytical semantics. Backend selection is recorded in AD-9; remote catalog and provider remain unselected.

### AD-3 — Preserve sources and recording identity [ADOPTED]

- **Binds:** R1, R2, R15, R16, R20, R28; import and reprocessing.
- **Prevents:** Regeneration depending on external paths or grouping erasing individual recording provenance.
- **Rule:** Copy original log bytes into application-managed storage, retaining contributing file and source-folder provenance; do not remove external originals. Derived telemetry is regenerable. Keep mappings and alignment corrections as interpretation metadata. Sessions may contain multiple logs without WPILog. Apply R15 Hoot run/replay boundaries and R16 REV metadata/manual-attachment rules; a shared directory alone never groups REV recordings. One practice WPILog establishes one practice session. Return per-file outcomes and explicit rejection of unsupported REVLOG versions. Desktop import reviews the whole grouping plan before execution; ambiguous attachments require explicit choices through shared core rules. Skip identical file contents already imported under the same robot, regardless of filename or folder, and publish only completed imports. Identical contents assigned to another robot require an explicit choice; never silently skip, reassign or import them under the new robot. Recheck these conditions inside publication serialization; return newly discovered unresolved choices without holding a lock during user interaction. Local LC-10 records this policy. Failure, cancellation or storage exhaustion retains already committed imports; unfinished files remain failed or not processed, never successful. Retry uses the same duplicate/publication rules.

Import assumes files copied from another machine, typically after recording. No special live-recording detection, stability waiting or changing-file deferral workflow is required. Decode the supplied bytes according to the format rules, including supported abrupt-power-loss endings; absence of a clean recording shutdown is not by itself an import failure. Ordinary read/decode failures and atomic completed-import publication still apply. Completed import means successful processing/publication of the supplied file, not proof that the recorder shut down cleanly.

Local desktop and CLI imports may prepare concurrently. Serialize the final duplicate check and publication per local catalog across processes, checking fresh committed state and holding serialization through commit or rollback. Preserve per-file partial success and consistent concurrent readers. Resolve uncertain commit outcomes from durable source/operation identities before retrying. This policy requires no background service; the cross-process mechanism and bounded wait behavior remain shared implementation decisions.

Backup scope includes retained originals and all durable library records, preserving identities, provenance, publication records, mappings, alignment, knowledge, saved analyses and execution history at a consistent recovery point. Derived telemetry may be omitted only through a restore workflow that regenerates it from backed-up originals while preserving identity and interpretation; omitting required referenced files from a catalog copy is not a valid backup. Verify restoration into a separate library with external source paths unavailable. Transient UI preferences are outside the required scope. History does not imply retained query results or reproducible historical snapshots. Backup format, consistency mechanism, scheduling, destination and regeneration-version compatibility remain downstream decisions; local LC-8 records this accepted scope.

Retain managed originals until explicit deletion through shared application operations. Age, season changes and disk pressure never authorize automatic original deletion. Automatic cleanup is limited to abandoned temporary files and obsolete derived files no longer required by committed state or running queries; it does not delete durable library records. Coordinate across desktop/CLI processes and protect active import, regeneration and backup work. If abandonment or absence of live references cannot be established, defer reclamation. Explicit deletion semantics and cleanup mechanisms remain downstream decisions; local LC-9 records this accepted policy.

### AD-4 — Explicit session time and continuity [ADOPTED]

- **Binds:** R4, R17; query, alignment and chart features.
- **Prevents:** File-start zeroing or missing offsets masquerading as synchronized telemetry.
- **Rule:** Preserve source time and expose session_time_us = source_time_us + offset_us. Use WPILog as reference when present, otherwise another recording. Prefer clock anchors, then multiple shared transitions, then correlation/manual adjustment with overlay preview. Expose method, offset and measured uncertainty or unknown status to users, SQL and agents. Never present ambiguous/reset-crossing clocks as synchronized or carry values across unestablished continuity. Drift correction is deferred.

First-release correction runs through CLI/core candidate creation and explicit apply. A candidate binds the recordings and starting alignment/interpretation it was reviewed against. Its self-contained offline HTML report shows before/after signals, units, offsets, evidence, uncertainty and continuity boundaries without mutating the catalog. Apply commits that exact candidate only if its bound inputs still match; otherwise require a new preview. Failure preserves prior alignment. Desktop exposes status/warnings, not a correction editor. Manual acceptance does not manufacture measured confidence or continuity.

### AD-5 — Raw observations plus sample-driven analytical views [ADOPTED]

- **Binds:** R4, R7, R8, R13, R17, R22; ingestion and query semantics.
- **Prevents:** Interfaces choosing incompatible default sampling or losing original observations through resampling.
- **Rule:** Expose queryable raw observations with source timestamps and provenance. Provide robot-scoped analytical views resolving field identities and carrying the last known value forward only within established alignment/continuity boundaries. Default views are sample-driven, not per-loop or uniformly resampled. Explicit sampling remains query logic. Charts and agents use these same semantics; rendering does not establish synchronization.

### AD-6 — Queries retain their starting view [ADOPTED]

- **Binds:** R21, R29; concurrent desktop/CLI, import, mapping, alignment and query features.
- **Prevents:** Completed imports or edits changing inputs underneath an in-flight analysis.
- **Rule:** Each query uses one consistent starting view of file membership and interpretation metadata, including robot schema, field identities, mappings and alignment. Completed changes become visible to subsequent queries. Storage publication and cleanup must preserve every running query's inputs for its lifetime. Execution identity, outcome and starting-view association remain distinct from later runs; retained results identify their own run even after failure/cancellation or relevant committed changes. Rerun is explicit and uses current inputs without changing filters. The storage feature must settle the transaction/process coordination mechanism before dependent features implement it.

Telemetry, mappings, alignment and publication records share one DuckLake transaction boundary. Related changes commit atomically, and each query reads them from one consistent starting snapshot. Retained original bytes remain managed files; their staging and recovery must support complete publication. Application coordination still owns logical-source uniqueness and reader-safe file cleanup. Knowledge, saved analyses and execution history also reside in this catalog under AD-9; their operation-specific transaction boundaries preserve AD-7, AD-11 and AD-12.

### AD-7 — Reusable knowledge supports open-ended analysis [ADOPTED]

- **Binds:** R14, R19, R27; agent skills, CLI persistence, knowledge and history.
- **Prevents:** Knowledge existing only in agent memory, applying outside its scope, or constraining analyses to saved SQL templates.
- **Rule:** Persist reusable domain definitions/facts with applicability such as season and robot, and their source. Both agent skills can discover, save and refine them without an explicit remember-this command. Agent inference is not automatically user-confirmed fact. Prior SQL is discoverable through searchable query history. Do not require reusable analyses to be parameterized SQL definitions. The desktop knowledge viewer reads the same sourced, scoped records and has no mutation authority; CLI/agents maintain them. Saved SQL/chart analyses remain a separate entity under AD-11, not the knowledge representation.

### AD-8 — Offline first release, required cloud sharing follow-on [ADOPTED]

- **Binds:** R23, R24; deployment, persistence identity and later sync/web/MCP boundaries.
- **Prevents:** A team service becoming necessary for local work or local identities obstructing later synchronization.
- **Rule:** First release includes offline desktop/CLI, external skills, persistent knowledge, searchable history, explicit saved analyses, basic charts and accepted first-release UX capabilities under R1-R22 and R25-R30. Establish stable entity identities and internal change tracking suitable for later synchronization. Shared cloud data access for a small analyst team and browser-link analysis sharing are required follow-on capabilities, not first-release gates. Initial shared-data queries execute on analyst machines; local import and analysis remain usable without cloud access when their inputs are locally available. Hosted execution for shared interactive analyses is a separate deployment concern, not a prerequisite for local querying. Team synchronization, web application and shared MCP remain later delivery. Later offline knowledge/mapping reconciliation automatically merges compatible edits and flags conflicts; user-facing revision management is not required. No cloud provider or sync engine is selected.

### AD-9 — DuckLake selected; integration follows evidence [ADOPTED]

- **Binds:** Persistence implementation and planning.
- **Prevents:** Independent backend choices or treating screening results as production validation or a complete synchronization design.
- **Rule:** Use DuckLake as the starting storage backend with DuckDB queries and SQLite in WAL mode as its local catalog, selected by the user on 2026-11-10 after evidence review. Plain Parquet with an application-owned catalog remains comparison evidence, not a parallel implementation target. Preserve shared query/snapshot rules. Use the catalog organization and durable-record placement below; settle physical schemas, publication/process coordination and reader retention before dependent persistence implementation. Validate native packaging, the packaged SQLite WAL-reset fix, WAL activation, bounded contention/checkpoint behavior, offline operation, recovery and cleanup on the supported targets. Evaluate later collaboration alternatives: all application tables in DuckLake with application-level exchange over S3-compatible storage, or telemetry storage plus a dedicated metadata synchronization layer. No remote catalog, provider, sync engine or dependency version is selected here; no general-purpose multi-backend abstraction is required.

Use one local DuckLake catalog for all robots and seasons in the local library, as approved on 2026-11-10. Explicit season-specific robot identities preserve interpretation isolation under AD-2; sharing a catalog does not merge incompatible field identities or types. SQL selects participating data without hidden robot filters. Physical table/schema layout remains a downstream implementation decision; remote catalog topology remains open.

Store knowledge, saved SQL/chart analyses and query execution history as application tables in this same local DuckLake catalog, as approved on 2026-11-10. Access them through DuckLake and shared core operations, without directly editing DuckLake's internal SQLite catalog tables. Transient UI preferences live separately. Preserve the distinct entities and mutation semantics of AD-7, AD-11 and AD-12. This placement supports a common library backup scope but does not itself define backup consistency, cloud promotion or reconciliation. Analysis and knowledge features retain their existing epic ownership.

### AD-10 — Analysis handoff includes context and continuation [ADOPTED]

- **Binds:** R24; analysis authoring, sharing and receiving interfaces.
- **Prevents:** Sharing ending at a screenshot or SQL fragment that recipients cannot interact with or extend.
- **Rule:** An analyst can share a browser link through which a teammate reads and interacts with an analysis and can copy and extend it. Support accompanying explanatory context. Analysis tools consume the shared robot identity, mapping, alignment and query semantics of AD-1–AD-6; the integration contract must define access to those semantics before an adapter is implemented. Notebook software, embedding mechanism and hosting topology remain unselected.

### AD-11 - Saved analysis, working copy and execution are distinct [ADOPTED]

- **Binds:** R4, R13, R14, R26 and accepted UX saved-analysis/history flows; analysis, persistence and desktop/CLI adapters.
- **Prevents:** Running exploratory SQL overwriting a saved definition, or later edits changing what a historical execution means.
- **Rule:** A named saved analysis owns SQL and chart type/axes/series as one explicitly saved configuration. Working edits are not committed by running. Each execution records its own SQL, context, time and outcome; chart setup is restored from that execution only when recorded, never borrowed from the saved analysis's later state. Open-as-draft copies without executing; rerun creates a new execution against current committed inputs and preserves the original record and saved analysis. Neither saved analyses nor history imply retained result snapshots, automatic runs after import, automatic filter expansion or identical rerun results. Missing/incompatible chart columns preserve fresh table results and configuration for repair; never substitute columns or a previous chart silently.

### AD-12 - Shared mutations preserve committed state on failure or conflict [ADOPTED]

- **Binds:** R8, R20, R21, R28, R29 and accepted UX recovery flows; core persistence, import, mapping, alignment and analysis adapters.
- **Prevents:** Partial success being reported as a complete save, stale clients overwriting concurrent edits, or adapter-specific retry losing work.
- **Rule:** Shared core mutation results distinguish committed success, validation failure, conflict and operational failure. Saved SQL/chart configuration and related interpretation updates publish atomically at their required consistency boundary. A failed save/apply leaves the prior committed state unchanged; stale saved-analysis/mapping writes are rejected rather than silently overwriting concurrent changes. Adapters retain working edits and expose explicit recovery; a result is not successful until persistence commits. Mapping validation rejects incompatible meaning/unit/type, ambiguous targets and cycles; confirmed removal changes interpretation only, never source bytes. Import batches may partially succeed only through completed per-file publication under AD-3. Exact revision, transaction and retry mechanisms are one shared downstream contract, not per-adapter choices.

## Delivery and Structural Seed

Use the accepted egui/eframe and egui_plot framework direction. Exact compatible dependency pins belong to platform setup, before implementation; the existing GPUI executable is an experiment. Maintain Windows x64, Linux x64 and Apple Silicon macOS build support from the beginning. Verify Windows desktop and CLI incrementally; Linux/macOS execution and packaging verification are deferred to release preparation under the initiative development platform verification policy. One binary is preferred, not required. No migration from bigdata is required.

The local application owns retained originals, regenerable telemetry, catalog/interpretation metadata, domain knowledge, saved SQL/chart analyses and execution history. Durable application records reside in the local DuckLake catalog under AD-9; original log bytes remain managed files and transient UI preferences live separately. Physical table/file layout remains the storage decision. No always-on cloud service is needed for first-release operation. Native process coordination remains a storage integration decision, not an assumed daemon requirement.

## Capability → Architecture Map

| Capability / Area | Lives in | Governed by |
| --- | --- | --- |
| R1, R2, R15, R16 import, robot/session catalog and recordings | Core import/catalog and decoders | AD-1–AD-3, AD-6 |
| R3 catalog and field inspection | Core discovery; desktop/CLI adapters | AD-1, AD-2 |
| R4 SQL and cross-session analysis | Core query services | AD-2, AD-4–AD-6, AD-9 |
| R5, R6, R12 CLI and external agents | CLI and Claude Code/Codex skills | AD-1, AD-7 |
| R7, R8 field descriptions and rename-only mapping | Core interpretation metadata | AD-2, AD-5, AD-6 |
| R9 Hawk Scope naming | Desktop, CLI documentation and both skills | Product name: Hawk Scope |
| R10, R11, R13 redesigned desktop and basic charts | egui/eframe and egui_plot adapter | AD-1, AD-4, AD-5; accepted egui ADR |
| R14, R19 searchable history, rerun and persistent knowledge | Core history and knowledge | AD-1, AD-7 |
| R17 synchronization | Core/CLI candidates and apply; offline HTML preview; desktop status | AD-4-AD-6, AD-12 |
| R18 cross-platform delivery | Platform setup/build and packaging | AD-1, AD-8; Delivery and Structural Seed |
| R20 retained originals | Core import and storage lifecycle | AD-3 |
| R21 offline concurrent work | Core query and persistence | AD-1, AD-6, AD-8 |
| R22 raw and analytical views | Core query services | AD-4, AD-5 |
| R23 shared cloud data with analyst-local queries | Follow-on cloud storage/catalog integration | AD-1–AD-6, AD-8, AD-9 |
| R24 browser-link analysis handoff | Follow-on analysis authoring and sharing adapters | AD-8, AD-10 |
| R25, R28 practice names/tags, grouping preview and recovery | Core catalog/import; desktop adapter | AD-1-AD-3, AD-12 |
| R26, R29 named SQL/chart save, history and recovery | Core saved-analysis/execution services; desktop/CLI adapters | AD-6, AD-7, AD-11, AD-12 |
| R27, R30 read-only knowledge and managed-storage visibility | Core discovery/knowledge/storage; desktop presentation | AD-1, AD-3, AD-7 |
| Later team sync, web and MCP | Future adapters and reconciliation | AD-6, AD-8, AD-9 |

## Evidence and Remaining Validation

The [marimo embedding feasibility review](research-marimo-embedding.md) compares managed local browser launch, native webview embedding and hosted notebooks. It is documentation research, not a runtime validation or dependency adoption. Managed local browser launch is the accepted first experiment; native embedding is deferred. Neither is dependency adoption or an implemented experiment.

The [2026-11-09 bigdata handoff](../../../../bigdata/docs/parquet-ducklake-agent-handoff.txt) records completed detailed analysis and all four follow-up screening experiments: actual application queries, concurrent ingestion/readers, maintenance and catalog topology. It supersedes earlier pending statements. Focused forward-fill favors safely pruned Parquet in tested cases; broad analysis, setup/memory and metadata-heavy workloads favor DuckLake in others. Neither is universally faster. The report recommends one catalog with per-robot tables if adopting DuckLake. The user subsequently selected one local catalog under AD-9; per-robot physical tables remain an implementation choice, not adoption established by this experiment.

These are bounded Windows experiments, not production adoption or a full cross-platform acceptance run. The tested native dev host with release shared DuckDB passed; full Rust release packaging remains unverified. Preserve the report's cache, sample-count, durability and synthetic-versus-actual-app qualifications.

Later [source-selection](experiments/source-selection/report.md), [PostgreSQL multiplayer](experiments/multiplayer/report.md) and [Quack catalog](experiments/quack/report.md) experiments are recorded in the memlog. Bounded tests support selected-source pruning and same-host catalog/snapshot/recovery behavior; they also reproduced concurrent duplicate-source publication without application uniqueness enforcement. These reports do not establish production logical-source uniqueness, multi-host cloud/IAM/network resilience, offline merge or native release packaging. The accepted conditional DuckLake mapping responsibility split is in AD-2; no backend/provider/catalog adoption follows from these experiments.

Remaining acceptance work: define workload scales and performance/build budgets; map existing evidence to those criteria; validate production import/publication, recovery and active-reader cleanup; verify clean/incremental builds, package size and cold offline launch on all target platforms. At initial storage adoption, assess a credible path to required R23–R24 cloud access and analysis sharing; implementation remains follow-on. Evaluate offline metadata merge and interrupted sync separately. Reuse completed experiments when they satisfy a criterion.

**Validation obligations for the downstream storage/query contracts:** Query optimization must preserve forward-fill dependencies, robot schema and exact timestamp/identifier precision; validate these in the shared query contract. Lazy view creation and safe session pruning remain useful evaluation findings. Query DuckLake's committed catalog state rather than globbing its Parquet files; separate application metadata needs explicit snapshot/transaction coordination.

## Deferred

These are gated downstream decisions, not permission for each feature to choose independently.

DuckLake or a similar lake on S3-compatible storage is the proposed cloud starting point, not a selected backend or provider. A DuckLake evaluation must account for its separate SQL catalog as well as object storage. Local SQLite catalog screening does not establish a shared remote catalog topology. Marimo is an analysis-environment candidate; native embedding and self-hosted operation require feasibility validation and do not replace existing first-release desktop requirements.

| Decision | Revisit before |
| --- | --- |
| Process coordination, physical schema, publication/recovery and cleanup protocol | Production persistence implementation; DuckLake, local SQLite-WAL and one local catalog across robots/seasons and durable-record placement are selected under AD-9, remaining integration needs one shared contract |
| Query column/API shapes, read-only SQL enforcement, tie ordering, alias collisions, value age/provenance and staleness rules | Query contract implementation; analysis SQL is read-only and persistent writes use shared core operations under accepted local LC-2; enforce AD-2 and AD-4 through AD-6 across interfaces |
| Alignment error thresholds and continuity detection details | Alignment implementation using paired fixtures; drift correction remains later scope |
| Minimum OS versions, toolchains, dependency pins and build hosts | Platform setup, before feature implementation depends on native components; initial targets are Windows x64, Linux x64 and Apple Silicon macOS ARM64 |
| Chart configuration encoding, incompatible-result validation and performance limits; agent-to-chart handoff | Analysis/chart implementation; accepted line/scatter/bar and hover/zoom/pan/series behavior live in UX; notebook, embedded terminal and Rerun integration are not commitments |
| Knowledge representation/scope matching, saved-analysis/history API and record schemas | Knowledge/analysis/history implementation; preserve AD-7 and AD-11 ownership and execution semantics |
| Revision checks, atomic save/publication, alignment candidate binding and retry/idempotency encoding | Shared core/storage contract before mutation adapters; enforce AD-3, AD-4, AD-6 and AD-12 |
| Archive layout, content fingerprint encoding, cross-robot duplicate resolution choices, explicit deletion semantics, cleanup mechanism, backup/restore mechanism, upgrades and diagnostic/logging policy | Storage lifecycle/operational design, before release; AD-3 settles retention, automatic cleanup eligibility, backup scope and restore verification; retained originals alone are not a backup |
| Sync protocol/transport, authentication, team access, hosting and service operations | Later collaboration design; compare both AD-9 approaches, preserve offline operation and merge-or-flag behavior |
| Remote query engines or serving caches, including ClickHouse | Measured web/shared-query requirements; no cloud engine is required by this spine |
| Shared catalog authority, publication permissions, concurrent writers, local data availability, and analyst count/data/network budgets | Cloud storage integration design, before R23 implementation; assess existing storage choices against required follow-on access |
| Analysis context/provenance format, copy behavior, data/interpretation retention and rerun guarantees | Shared analysis contract, before R24 implementation; distinguish original results from reruns against changed inputs |
| Notebook selection, core integration, local browser versus native embedding, hosted runtime isolation/access and deployment operations | Analysis integration design, before R24 implementation; marimo remains a candidate |





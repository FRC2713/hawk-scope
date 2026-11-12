# Proposed implementation breakdown

UX update, 2026-11-11: the [current spines](../ux-telemetry-catalog/ux-telemetry-catalog.md) supersede the explorer/document shell. Story 2.1's correction covers Catalog/SQL, one-file import, contextual robot creation, session/field inspection and exact results. It does not pull charts, history, saved analyses, full batch resolution, mappings or knowledge forward. Their [retained UX requirements](../ux-telemetry-catalog/deferred-scope.md) are implemented in the owners below. Earlier draft JSON/review records are historical inputs, not current UI contracts.

Status, 2026-11-11: split and delivery order approved. Active epic envelopes are in ../tickets/. Story 2.1 is complete and accepted following automated verification, thorough review and the user's final Windows acceptance confirmation. Story 2.2 is the next draft to refine. Other candidates remain subject to their active indices, epic refinement and shared-contract gates.

The split follows independently usable outcomes: local catalog, trustworthy comparisons, reusable analysis workspace, and agent knowledge. Each increment is delivered and verified; cloud and browser sharing remain required follow-on work. Shared core/schema/UI code is a single ordered lane, not parallel feature branches.

Before production work: complete the integration contracts for the selected DuckLake backend, settle the shared query contract and define the three-platform build matrix. Backend selection was approved 2026-11-10; local SQLite-WAL, one catalog across robots/seasons and durable-record placement are selected; concrete process coordination and production validation remain open. Reuse completed storage experiments; rerun only evidence gaps. These gates block the first dependent story, not UX finalization.

The GPUI feasibility spike and its plan remain historical evidence; only location/reference metadata changed. The active epic tree is established. The historical spike is in ../backlog relative to the initiative folder, with its built/review state unchanged; no builds started.

## Prerequisite ownership and refinement gates

Epic 2 owns the opening decisions before story 2.1 can start: DuckLake integration/evidence matrix, transaction/process coordination and publication/reader lifetime, robot-scoped identity, minimal raw-query and structured CLI/error contracts, and OS/build matrix with fixture/runners/budgets. Record these as adopted shared contracts in architecture; no feature chooses them independently. These are planning gates within the opening epic, not unimplemented work hidden inside a shipping tracer.

Epic 2 also owns the minimum archive/content identity, reader-safe cleanup, backup/restore, upgrade and diagnostic contracts. Accepted scope is recorded in local architecture LC-8 through LC-10. Stories 2.7-2.9 implement regeneration, backup/restore and maintenance before the cleanup sweep and package verification in 2.11. This does not imply a backup scheduler, cloud destination or general migration framework.

Epic 3 extends the established raw-query contract with analytical ordering, staleness/provenance and alignment/continuity rules before 3.1. Its initial fixture uses known same-recording/reference continuity; automated cross-recording alignment arrives in 3.3. Story 3.5 extends and verifies starting-view guarantees for mappings/alignment, rather than introducing transaction safety for the first time.

Epic 5 extends the existing structured CLI with skill-specific discovery and knowledge applicability before 5.1. Opening tracer refinement should include a minimal persisted query/execution in epic 4 and one sourced knowledge note in epic 5, so each touches its new persistence boundary. Later stories supply the full interaction/recovery set. Real fixtures, expected rows, fault injection, platform runners and budgets must be named when refining executable entries; example mock data is not a verification fixture.

Cross-cutting ownership: epic 2 (Local catalog) implements the initial R7 robot-isolation, R21 publication/query lifetime and R29 failure-retention obligations as constraints. Epic 3 (Trusted analysis) owns full interpretation/concurrency acceptance; epic 4 (Analysis workspace) owns workspace-recovery acceptance. R4 engine/interpretation belongs to epic 3 and its workspace to epic 4; R5 base CLI belongs to epic 2 and agent-facing completion to epic 5 (Agent knowledge); R10 catalog shell belongs to epic 2 and analysis composition to epic 4. All later epics consume the published shared contracts.

## Ownership and dependencies

### 2. Import and find telemetry offline

Owns: R1, R2, R3, R5, R9, R10, R11, R15, R18, R20, R25, R28, R30. Prerequisite: none.

Owns core/platform/storage publication, decoders and catalog UI. Raw-query tracer proves integration; full interpretation belongs to epic 3.

Draft story index: [epic-local-catalog/tickets/tickets.toml](../tickets/epic-local-catalog/tickets/tickets.toml) is authoritative for IDs, gates and dependencies. This replaces the eight unmaterialized candidates; no existing story IDs were renumbered. Baseline safety is required in 2.1; 2.2 extends and stress-verifies it. All entries share an ordered core/schema/UI lane. The epic remains unrefined until shared contracts are finalized.

| Story | Deliverable | Runnable acceptance | Depends on |
|---|---|---|---|
| 2.1 Import one WPILog through desktop and CLI | One real WPILog through production egui/core/DuckLake/CLI; minimum safe publication, duplicate enforcement, raw read-only queries and native baseline. | Reopen the same robot/session and expected raw rows in both adapters; failed writes/imports preserve committed state; launch on Windows; Linux/macOS checks are deferred to release preparation. | Complete and accepted; mechanisms and acceptance evidence in its plan |
| 2.2 Publish concurrent imports without duplicates or partial success | Concurrent preparation, serialized publication, duplicate/choice enforcement and durable retry/recovery; supplies batch outcome contract. | Simultaneous imports, held reader, interruption and disk-full fixtures preserve one publication and consistent inputs. | 2.1 |
| 2.3 Import Hoot runs and preserve replay boundaries | Hoot multi-bus native runs, match association, separate replays and ambiguous flat-file fallback. | Real intact/replay/flat fixtures preserve expected recordings and provenance without WPILog; compare raw timestamps, types, exact values, duplicate multiplicity and source order against `HootReader::updates` plus schema, including collisions, projection and batching. Validate alignment separately. | 2.2 |
| 2.5 Review mixed batches and recover per-file outcomes | Whole-batch review and per-file results/retry/cancel UI over established core contracts; preserved Create robot intake. | Mixed batch and failures retain prior successes and unresolved choices; retries skip same-robot content duplicates. | 2.3 |
| 2.6 Find practice sessions and locate managed data | Catalog/field discovery, practice names/tags/search and managed size/folder/copy-path actions. | Practice edits persist with stable provenance; competition edits absent; unavailable file browser leaves usable path. | 2.5 |
| 2.7 Regenerate telemetry from retained originals | Regenerate telemetry from managed originals through safe replacement/publication. | External paths unavailable; expected raw rows and identities survive regeneration and interrupted replacement. | 2.6 |
| 2.8 Back up and restore a consistent local library | Consistent backup/restore workflow with regeneration when derived telemetry is omitted. | Restore separately without external originals; verify durable records, associations and raw results; incomplete backup fails safely. | 2.7 |
| 2.9 Maintain the library without removing live data | Reader-safe temporary/obsolete-derived cleanup, minimum version/upgrade policy and actionable recovery diagnostics. | Active work and originals remain intact during maintenance; unsupported version refuses modification. | 2.8 |
| 2.10 Refactor sweep | Cleanup only from plans and deferred reviews; no missing feature implementation. | Existing checks pass and the recorded cleanup list is accounted for. | 2.1, 2.2, 2.3, 2.5, 2.6, 2.7, 2.8, 2.9 |
| 2.11 Verify and deliver the offline catalog | Installed Windows catalog increment and integrated verification; supplies verified contracts to epic 3. Maintain Linux/macOS packaging for release preparation. | The Windows package passes mixed-format, query, concurrency and lifecycle journeys against named fixtures and budgets. Linux/macOS verification is deferred to release preparation and does not block epic 3. | 2.10 |

Hoot story 2.3 follows the [2026-11-11 upstream handoff and preservation contract](../tickets/epic-local-catalog/architecture-local-catalog/fixture-inspection.md#hoot-repository-handoff-2026-11-11). The physical row-count gap is assembly layout; sparse exports have an explicitly last-update-wins contract and are not an observation-preserving baseline.

### 3. Compare recordings with trustworthy interpretation

Owns: R4, R7, R8, R17, R21, R22. Prerequisite: 2.

Owns shared query interpretation, mapping/alignment services and their interfaces. The query contract is shared by all later adapters.

| Story | Deliverable | Runnable acceptance | Depends on |
|---|---|---|---|
| 3.1 Query two sessions through one interpretation contract | Deliver a cross-session query in CLI and desktop preserving robot attribution, raw access and source/reset boundaries. Record tie ordering, provenance/staleness and continuity rules under the established read-only SQL boundary before implementing views. **Gate:** Analytical query shapes and continuity/staleness rules must be settled; SQL owns selection and analysis SQL remains read-only. | A two-session fixture has exact raw observations and expected sample-driven analytical rows through both adapters. | 2.end |
| 3.2 Manage equivalent field renames | Implement robot-scoped shared mapping operations and desktop Fields & mappings, including incompatible fields, cycles, stale edit and removal behavior. | Query a signal before/after rename; another robot and changed unit/type remain distinct; concurrent edit is rejected. | 3.1 |
| 3.3 Establish alignment from clock evidence | Implement reference choice, anchor and repeated-transition alignment, offset/method/uncertainty exposure and reset-safe analytical views. **Gate:** Validate numerical confidence thresholds on paired fixtures before claiming established alignment. | Paired staggered/repeated-enable/reset fixtures show correct offsets or explicit unknown without unsafe carry-forward. | 3.2 |
| 3.4 Preview and apply alignment candidates | Support correlation/manual candidates through CLI and self-contained local HTML before/after report; explicit apply checks the preview baseline. | Review candidate offline; preview mutates nothing; apply changes later queries while stale candidate fails safely. | 3.3 |
| 3.5 Keep running queries consistent during changes | Implement shared starting-view retention and change notices across imports/mapping/alignment edits, cancellation and resource cleanup. | A concurrent desktop/CLI test retains old inputs for running queries and exposes changes only to new runs; cancellation releases resources. | 3.4 |
| 3.6 Refactor sweep | Cleanup only from the interpretation feature plans and review findings. | All interpretation tests retain exact results after cleanup. | 3.1, 3.2, 3.3, 3.4, 3.5 |
| 3.7 Verify and deliver interpreted comparisons | Package the integrated mapping/alignment/query increment and execute comparison fixtures through both adapters. | An installed build compares two sessions across a rename and offset while preserving unknown/reset boundaries. | 3.6 |

### 4. Save and reuse local analyses

Owns: R4, R10, R13, R14, R26, R29. Prerequisite: 3.

Owns editor/results/charts, saved analyses, execution history and workspace recovery. Uses epic 3 interpretation without redefining it.

| Story | Deliverable | Runnable acceptance | Depends on |
|---|---|---|---|
| 4.1 Extend the SQL workspace for reusable analysis | Extend the compact Catalog/SQL interface with identifiable working queries, interpreted field discovery and fresh results. Refine any additional navigation at this story; the former explorer/tab shell is not binding. | Open a query, prefill optional session filters, edit to query other catalog data and run offline. | 3.end |
| 4.2 Chart current results and repair incompatible settings | Implement line/scatter/bar, hover, zoom/pan and series toggles with visible axes/context and table fallback. | Compare chart values with query rows, toggle series and change SQL to remove a plotted column without showing stale chart output. | 4.1 |
| 4.3 Persist explicitly saved analyses | Save name/SQL/chart configuration separately from execution records; implement dirty state and Save/Discard/Cancel. | Restart and rerun saved analysis; an exploratory run does not overwrite it; import does not rerun or widen filters. | 4.2 |
| 4.4 Browse and reuse execution history | Implement history distinct from saved analyses, execution metadata/search, Open as new draft and explicit Rerun for desktop and CLI consumers. Refine entry placement without restoring a redundant sidebar. | Search completed/failed/cancelled runs; opening does not execute; rerun adds a record without mutating saved analysis. | 4.3 |
| 4.5 Recover edits and query results without silent loss | Implement save failures/conflicts, retained drafts, query cancellation/previous-run labels and changed-input notices. | Force write failure/concurrent edit/cancellation; recover or save a copy with no silently lost edits or mislabeled results. | 4.4 |
| 4.6 Refactor sweep | Cleanup only from workspace plans and deferred review findings. | Workspace regression checks pass after scoped cleanup. | 4.1, 4.2, 4.3, 4.4, 4.5 |
| 4.7 Verify and deliver the offline analysis workspace | Package the full offline investigation journey and check native focus, keyboard access, scaling and recovery on Windows; Linux/macOS checks are deferred to release preparation. | An installed build saves, reopens and reruns an analysis from new data offline with correct history and charts. | 4.6 |

### 5. Answer questions with reusable sourced knowledge

Owns: R5, R6, R12, R19, R27. Prerequisite: 4.

Owns agent skill contracts, knowledge persistence/applicability and read-only desktop viewer. Final integrated checks verify existing capabilities rather than defer feature work.

| Story | Deliverable | Runnable acceptance | Depends on |
|---|---|---|---|
| 5.1 Answer one question through a headless skill | Complete the machine-readable CLI contract and one supported agent skill from catalog/schema discovery through executed query to cited session evidence. **Gate:** Extend the already-established structured CLI contract with skill-specific discovery and knowledge applicability rules before agent consumers depend on them. | A fresh agent conversation answers an agreed robot question using actual CLI query output, with desktop closed. | 4.end |
| 5.2 Persist and retrieve scoped knowledge | Implement source/applicability/inferred-confirmed metadata and shared CLI discovery/save/refinement without mandatory remember prompts. | A new conversation retrieves applicable knowledge and excludes a different robot/season while retaining source and inference status. | 5.1 |
| 5.3 Support both agents and historical reuse | Deliver Claude Code and Codex skills for general, match and robot questions, headless ingestion, history search and knowledge refinement. | Run the agreed question set in both agents and reuse prior SQL in a later conversation without hidden desktop selection. | 5.2 |
| 5.4 Inspect knowledge on demand | Implement a read-only knowledge viewer with provenance/applicability and distinct loading/empty/filter/error states. Refine its on-demand entry without requiring an Advanced sidebar. | Inspect CLI-created knowledge in desktop; unavailable reads preserve filters and no desktop editing controls appear. | 5.3 |
| 5.5 Refactor sweep | Cleanup only from agent/knowledge implementation plans and deferred review findings. | Both skill smoke tests and shared CLI contract checks still pass. | 5.1, 5.2, 5.3, 5.4 |
| 5.6 Verify the first-release handoff | Deliver integrated packages/skills and demonstrate current plus retained deferred UX journeys using their then-current presentation; consolidate platform, failure and retained-source verification. | On installed builds, import two sessions across a rename, answer in desktop and both agents, recall knowledge later and verify offline desktop fallback. | 5.5 |

### 6. Publish shared data for analyst-local queries

Owns: R23. Prerequisite: 5.

Story slicing deferred until the follow-on UX and integration contracts are agreed. This epic remains required, not optional.

Done when: two analyst machines discover/query the same published sessions consistently, and locally available inputs remain usable offline. Set workload, publisher authority, authentication, concurrency and reconciliation before implementation.

### 7. Share browser analyses with context and continuation

Owns: R24. Prerequisite: 6.

Story slicing deferred until the follow-on UX and integration contracts are agreed. This epic remains required, not optional.

Done when: a recipient opens another analyst's link, reads context, interacts, copies and extends it. Set access, hosting, provenance, retention and rerun guarantees before implementation; marimo remains a candidate.

## Active epic records

Epic IDs 2-7 preserve the initiative's retired standalone ID 1. Story references above use these active IDs; the original proposed TOML/JSON are historical draft inputs, not the active tree.

- [epic-agent-knowledge](../tickets/epic-agent-knowledge/epic-agent-knowledge.md)
- [epic-analysis-workspace](../tickets/epic-analysis-workspace/epic-analysis-workspace.md)
- [epic-local-catalog](../tickets/epic-local-catalog/epic-local-catalog.md)
- [epic-shared-analysis](../tickets/epic-shared-analysis/epic-shared-analysis.md)
- [epic-shared-cloud-data](../tickets/epic-shared-cloud-data/epic-shared-cloud-data.md)
- [epic-trusted-analysis](../tickets/epic-trusted-analysis/epic-trusted-analysis.md)

Scope update 2026-11-11: REV is deferred indefinitely; story 2.4 and parent R16/local R9 are reserved but inactive. Story 2.5 now follows 2.3. Mixed-format checks mean WPILog and Hoot. See ../tickets/epic-local-catalog/architecture-local-catalog/deferred-rev-story.md.

Story 2.1 readiness update: its finalized story supersedes earlier pre-build product-refinement gates for this slice. Development planning resolves concrete mechanisms and records version/OS/limit choices; safety and applicable Windows native checks remain mandatory acceptance evidence. Linux/macOS checks follow the development platform verification policy.

## Development platform verification policy

User decision, 2026-11-11: Windows x64 is the incremental development and story-acceptance target throughout the project. Linux x64 and Apple Silicon macOS remain supported build and delivery targets. Maintain portable implementation and their build/package definitions, but do not require Linux/macOS builds, runtime tests, native human journeys, clean-host packaging checks or platform evidence to complete individual stories, epic handoffs or other development increments.

Verify Linux/macOS during release preparation before distributing a release that claims support for those platforms. Missing Linux/macOS evidence is deferred release work, not a development blocker and not a claimed pass. This policy supersedes earlier opening-increment, per-story and per-epic three-platform gates, including those in historical research/reviews. Windows functional, safety, review and applicable native/manual checks remain in force. This changes verification timing, not supported platforms or data-safety requirements.

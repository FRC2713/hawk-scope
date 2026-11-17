# Implementation delivery plan

UX update, 2026-11-11: the [current spines](../ux-telemetry-catalog/ux-telemetry-catalog.md) supersede the explorer/document shell. Story 2.1's correction covers Catalog/SQL, one-file import, contextual robot creation, session/field inspection and exact results. It does not pull charts, history, saved analyses, full batch resolution, mappings or knowledge forward. Their [retained UX requirements](../ux-telemetry-catalog/deferred-scope.md) are implemented in the owners below. Earlier draft JSON/review records are historical inputs, not current UI contracts.

Status, 2026-11-14: agent-first replan authorized for documentation only. tickets.py reports Epic 3 stories 3.1-3.7 built/in review, with 3.7 person-performed native acceptance pending. Epic 4 has no executable entries or implementation; its refinement draft is deferred. Epic 5 entries are planned for refinement, not started. Existing earlier statuses remain unchanged.

The split follows independently usable outcomes: local catalog, trustworthy comparisons, then agent queries/reports/history/knowledge; native analysis workspace is deferred. Each increment is delivered and verified; cloud and browser sharing remain required follow-on work. Shared core/schema/UI code is a single ordered lane, not parallel feature branches.

Before production work: complete the integration contracts for the selected DuckLake backend, settle the shared query contract and define the three-platform build matrix. Backend selection was approved 2026-11-10; local SQLite-WAL, one catalog across robots/seasons and durable-record placement are selected; concrete process coordination and production validation remain open. Reuse completed storage experiments; rerun only evidence gaps. These gates block the first dependent story, not UX finalization.

The GPUI feasibility spike and its plan remain historical evidence; only location/reference metadata changed. The active epic tree is established. The historical spike is in ../backlog relative to the initiative folder, with its built/review state unchanged; this replan starts no builds.

## Prerequisite ownership and refinement gates

Epic 2 owns the opening decisions before story 2.1 can start: DuckLake integration/evidence matrix, transaction/process coordination and publication/reader lifetime, robot-scoped identity, minimal raw-query and structured CLI/error contracts, and OS/build matrix with fixture/runners/budgets. Record these as adopted shared contracts in architecture; no feature chooses them independently. These are planning gates within the opening epic, not unimplemented work hidden inside a shipping tracer.

Epic 2 also owns the minimum archive/content identity, reader-safe cleanup, backup/restore, upgrade and diagnostic contracts. Accepted scope is recorded in local architecture LC-8 through LC-10. Stories 2.7-2.9 implement regeneration, backup/restore and maintenance before the cleanup sweep and package verification in 2.11. This does not imply a backup scheduler, cloud destination or general migration framework.

Epic 3 extends the established raw-query contract with analytical ordering, staleness/provenance and alignment/continuity rules before 3.1. Its initial fixture uses known same-recording/reference continuity; automated cross-recording alignment arrives in 3.3. Story 3.5 extends and verifies starting-view guarantees for mappings/alignment, rather than introducing transaction safety for the first time.

Epic 5 consumes the implemented structured CLI and verified query contracts directly. Its small opening tracer proves discovery/query/answer in both agents using existing run/snapshot identity; general HTML reports follow before reusable knowledge. Durable execution history is a separate Epic 5 story, not an Epic 4 prerequisite. First-write safety belongs to each feature, never a final recovery story.

Cross-cutting ownership: Epic 2 owns base catalog/storage/CLI and initial safety; Epic 3 owns R4 engine/interpretation and R21 concurrency. Epic 5 owns agent-facing R4/R5, history composition under R10/R14, reports R31 and active R29 recovery across all new work. Epic 4 retains only deferred R13/R26 and future R4/R10 workspace composition/R29 save controls. Existing desktop SQL, cancellation, previous-result labels and mutation protections stay active.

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

### Readable SQL increment — scheduled 2026-11-16

This is the next offline feature priority, before cloud work, rather than reopening delivered Epic 5 work. The current indexes and plans override historical status snapshots below: Epic 5 and all eight of its stories are now done; 3.7 still separately records pending person-performed acceptance. This planning change closes none of them.

| Story | Deliverable | Acceptance | Depends on |
|---|---|---|---|
| 3.8 Publish persistent names and raw query views | Durable naming and native observations views; headless tracer | Collisions, rename stability, migration/recovery and exact raw parity | 3.6 (includes 3.1–3.5) |
| 3.9 Publish readable analytical signal views | Native signals views reusing mapping/alignment | Exact analytical parity, isolation and measured preparation/query cost | 3.8 |
| 3.13 Publish raw views for direct DuckLake readers | Pinned-runtime gate, durable dependency graph, SQL discovery and fresh external raw tracer | Fresh read-only process under two attachment aliases; exact raw parity and atomic failure checks | 3.9 |
| 3.14 Publish analytical views with every interpretation change | One durable raw/analytical graph for desktop, CLI and external readers; retire redundant per-query registration; retain thin legacy wrappers and all mutation hooks | Shared-binding evidence, exact result/snapshot parity across all three paths, unchanged legacy SQL and atomic mutation failures | 3.13 |
| 3.15 Protect external readers during library maintenance | Native snapshot verification and conservative cleanup/reset guards | Unregistered held reader survives updates and maintenance; unsafe reclamation is refused | 3.14 |
| 3.16 Upgrade and recover durable query views | Explicit compatibility versions, archive reconstruction and repair | Existing-library upgrade and relocated restore pass fresh external queries; injected failures/retry preserve complete publications | 3.15 |
| 3.10 Use readable SQL across desktop CLI and agents | Shared discovery, editable templates and packaged skills | Four-task text assertions, adapter parity, history, snapshots and documented direct attachment | 3.16 |
| 3.11 Refactor sweep | Cleanup only from the extension | Accounted review findings and affected regressions | 3.8, 3.9, 3.13, 3.14, 3.15, 3.16, 3.10 |
| 3.12 Verify and deliver readable SQL | Installed Windows increment, person-performed rubric and both-agent conversations | Readability and known-result evidence; preserve 3.7 acceptance | 3.11, 3.7 |

The [readable SQL contract](../tickets/epic-trusted-analysis/readable-sql-contract.md) settles naming and compatibility before code. Existing 3.8–3.12 have refined leaves; new 3.13–3.16 are planned entries requiring refinement before execution. None of this planning authorizes implementation. No calendar dates or effort estimates were supplied; scheduling means priority and dependency order. Existing 3.6 cleanup and 5.6 closure are historical evidence, not acceptance of this new functionality. Epic 6 must consume 3.12 in addition to its Epic 5 handoff; no dependency is retrofitted into done stories.

Direct-access replan, 2026-11-16: [external-ducklake-contract.md](../tickets/epic-trusted-analysis/external-ducklake-contract.md) records static feasibility, upstream sources, pinned-runtime gates and the full lifecycle matrix. R33 belongs to Epic 3. Current board: 3.8 built/review, 3.9 in progress, 3.10–3.12 unstarted; preserve all their existing status evidence and active 3.9 work. New entries 3.13–3.16 are planned, require refinement, and do not authorize execution. 3.13 proves the riskiest native path first; all four complete before external support is advertised. 3.12 additionally verifies fresh external attachment and lifecycle evidence; 3.7 and completed Epic 5 stay intact. Automatic destructive cleanup must fail closed where external-reader safety cannot be proven; retention time or Hawk Scope locks alone are not sufficient. No user library is opened or migrated by this plan.

### 4. Save and reuse local analyses - deferred

Retained: R13 native chart editor and R26 saved SQL/chart workspace, including future R4/R10 composition and R29 save controls. No active release depends on Epic 4. On reactivation it consumes Epic 5 history rather than building a parallel service. No executable 4.x tickets exist; prior candidates retain their identifiers below.

| Historical candidate | Disposition |
|---|---|
| 4.1 Extend SQL workspace | Deferred; current desktop SQL stays supported in Epics 3/5. |
| 4.2 Native charts and configuration repair | Deferred intact under R13: line/scatter/bar, hover, zoom/pan, series, labels, table fallback. |
| 4.3 Explicitly saved analyses | Deferred intact under R26: SQL/chart configuration, dirty state, Save/Discard/Cancel, no auto-run/filter expansion. |
| 4.4 Execution history | Transferred to 5.8, with agent reuse in 5.3; no executable story was moved or renumbered. |
| 4.5 Recovery | Existing and new-write safety active in Epic 5 R7 and every touching story; only workspace-specific save controls deferred. |
| 4.6 Cleanup | Deferred workspace cleanup only. |
| 4.7 Workspace delivery | Deferred workspace checks only; active offline delivery is 5.6. |

### 5. Answer questions with agent queries and local reports

Owns: R4/R5 agent access, R6, R10 history composition, R12, R14, R19, R27, active R29 and R31. Depends directly on Epic 3, never Epic 4. [The story index](../tickets/epic-agent-knowledge/tickets/tickets.toml) is authoritative. Existing 5.1-5.6 candidate IDs are retained; 5.7 reports and 5.8 history are new. Table order is delivery order.

| Story | Deliverable | Runnable acceptance | Depends on |
|---|---|---|---|
| 5.1 Answer one question through both headless skills | Install minimal Hawk Scope skills for Claude Code and Codex, use explicit library selection, discover sessions and exact schema identifiers, execute one bounded read-only query and answer with SQL and source context. Preserve empty/error/cancellation and truncation semantics. A person runs a fresh conversation in each agent. | With desktop closed, run the same small known-result question in each agent; compare its executed query and answer to the independent expected result, including exact values and robot/session/source identity. | 3.1, 3.5 |
| 5.7 Create self-contained HTML analysis reports | Extend both skills to generate explanations and charts from executed query results in ordinary HTML files with all data/assets embedded, SQL, creation time and source context. Own output-folder, collision/no-overwrite and write-failure contracts; preserve precision, limits, continuity and unknowns. | Generate two reports from the small query fixture, verify distinct files and chart/data agreement, then move one and open it offline with library unavailable; no query or external asset request occurs. Inject a write failure and filename collision without changing the first report. | 5.1 |
| 5.2 Persist and retrieve scoped knowledge | After the query/report path, add shared CLI source/applicability/inferred-confirmed knowledge records and both skill workflows. First writes include revision/conflict handling, schema compatibility and backup/restore; retain independent source evidence when report files move. | Save a sourced note, recall it in a later conversation in each agent, exclude a different robot/season, reject a stale edit without lost input, and restore the same record and source context from backup. | 5.7 |
| 5.8 Search and reuse execution history safely | Add shared durable execution lifecycle and desktop/CLI history search, inspect, open-as-draft and explicit rerun. Own interrupted/pre-snapshot/persistence-failure semantics, SQL/context identity, first-write safety and backup compatibility; protect current SQL and previous-result labels. Follow knowledge schema work in the shared persistence lane. | Search successful, failed and cancelled executions after restart in desktop and CLI; exercise interruption and storage failure; opening preserves edits and executes nothing, explicit rerun adds a distinct record and preserves the original. Restore history from backup and verify cancellation/previous-result behavior. | 5.2 |
| 5.3 Support both agents and historical reuse | Expand both skill journeys from the tracer to general, match and robot questions, headless ingestion, history search/rerun and sourced knowledge refinement. Use explicit context and current-input rerun without restricting questions to saved templates. | In fresh conversations in both agents, run the bounded question set, find prior SQL, explicitly rerun after an input change, generate a new report and recall/refine applicable knowledge without altering prior executions or files. | 5.8 |
| 5.4 Inspect knowledge on demand | Add the standard-egui read-only knowledge viewer with source, applicability and inferred/confirmed status, preserving filters and loading/empty/no-match/error distinctions. Do not add a report browser or permanent new navigation shell. | Inspect CLI-created knowledge in desktop, filter to no matches and force a read failure; source context remains inspectable, filters survive retry and no knowledge editing controls appear. | 5.3 |
| 5.5 Refactor sweep | Cleanup only from implementation plans and deferred review findings across skills, reports, history and knowledge; missing scope becomes a separate story. | Run existing focused query/report/history/knowledge regressions and account for each recorded cleanup finding without changing scope. | 5.1, 5.7, 5.2, 5.8, 5.3, 5.4 |
| 5.6 Verify the first-release handoff | Package both skills and verify installed Windows import/query/report/history/knowledge plus current desktop recovery. Consolidate pending Epic 3 native acceptance with a person, preserve Linux/macOS release checks and exclude deferred native workspace acceptance. | From an installed package, demonstrate both agents answering and producing offline reports across a rename, history explicit rerun and later scoped recall; record person-performed Windows desktop acceptance and failure checks, plus honestly outstanding release-platform checks. | 5.5, 3.7 |

Query dependency evidence: 3.1 supplies discovery, typed results and attribution; 3.2 supplies equivalent names; 3.3 supplies alignment/uncertainty; 3.5 supplies starting-view concurrency/cancellation and includes 3.2/3.3 transitively. Pin 5.1 to 3.1 and 3.5. The existing 3.4 correction HTML is reuse evidence, not a new general-report dependency. Pin final 5.6 to 3.7 and keep its pending person-performed acceptance. Built/review is not done; refinement can proceed without changing provider status.

Contracts transferred from Epic 4: exact result/context transfer (5.1/5.7); durable execution lifecycle, history search/open-draft/rerun (5.8); first-write conflict/retry/backup/version safety (5.2 knowledge, 5.8 history); file collision/failure safety (5.7); existing SQL/cancel/previous-result protections (all touching stories, 5.8 integration and 5.6 delivery). Saved-analysis/configuration APIs are unnecessary for these consumers.

Reports are ordinary browser-opened files with embedded data/assets, explanations/charts, executed SQL, creation time and robot/session/source context. A new run creates a new file; opening never queries. No report database, report browser UI, embedded webview, notebook runtime or cloud sync. History/knowledge remain catalog records; report files are user-managed and not added to library backup scope. Story 5.7's approved refinement now defines output-root/filename and chart/size policy; settle knowledge schema in 5.2 and history interruption/persistence contract in 5.8.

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

## Replan decision and validation

Decision: 2026-11-14 - User-approved agent-first delivery supersedes the 2026-11-10 serial 3 -> 4 -> 5 order and native workspace first-release scope. Active order is 2 -> 3 -> 5 -> 6 -> 7; Epic 4 is retained deferred without a scheduled slot. R13/R26 remain deferred requirements, R14 and active R29 move to Epic 5, and R31 adds ordinary HTML reports. No built ticket, plan or acceptance status is rewritten. Architecture AD-8/AD-9/AD-11 release/ownership wording and UX history placement are superseded only as recorded in the initiative; adopted companions remain historical decision evidence pending their own reconciliation.

Story 5.1 is refined as of 2026-11-14: use the existing Comparison / Session A three-observation raw-versus-interpreted question, independent oracle and fresh conversations in both agents. The remaining seven entries require refinement; documentation work does not authorize builds. Knowledge follows the first query/report path; safety applies from each feature's first write. Shared core/CLI/schema changes use one ordered lane. 5.5 is cleanup only; 5.6 consolidates integrated delivery rather than postponing feature safety.

Validation, 2026-11-14: independent Ticket/Set/Tree/Dependencies review passed after recording refinement gates. All 30 defined initiative requirements have an owner or explicit deferral; all 10 Epic 5 requirements are covered by eight entries. At replan validation, ticket status reported no dependency conflicts and identified 5.1 as ready to refine, with none ready to start. The subsequent refinement record below supersedes that readiness snapshot. Existing 13 review and 4 done entries are unchanged; eight new entries are planned. Documentation whitespace checks pass; no runtime tests were run for this replan.

Refinement, 2026-11-14: [Story 5.1](../tickets/epic-agent-knowledge/tickets/story-answer-one-question-through-both-headless-skills.md) now defines seven acceptance criteria, the literal three-row oracle, installable both-agent delivery, actual conversation evidence, explicit existing-library selection and truthful failure/limit handling. Prerequisites 3.1/3.5 remain built/in review; 3.7 human acceptance remains pending for final integration. No implementation or plan was started.

Refinement, 2026-11-15: User approved [Story 5.7](../tickets/epic-agent-knowledge/tickets/story-create-self-contained-html-analysis-reports.md), including its output/asset/size defaults, eight acceptance criteria, offline browser verification and safe report publication. Fresh-context Ticket review found no blockers. The story is refined; its implementation has not started. Story 5.1 is built/in review with person-performed acceptance outstanding; its status and the 3.7 human gate remain unchanged. Six later Epic 5 entries still require refinement.

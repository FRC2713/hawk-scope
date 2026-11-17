---
type: initiative
title: "Robot telemetry catalog and agent analysis"
sources:
  - _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md
  - _bmad-output/initiative-telemetry-catalog/research-readable-sql/research-readable-sql.md
  - _bmad-output/initiative-telemetry-catalog/intent.md
  - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
  - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
  - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
companions:
  - _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md
  - _bmad-output/initiative-telemetry-catalog/research-readable-sql/research-readable-sql.md
  - _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md
  - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
  - _bmad-output/initiative-telemetry-catalog/research-telemetry-storage/research-telemetry-storage.md
  - ../bigdata/docs/parquet-ducklake-agent-handoff.txt
  - _bmad-output/initiative-telemetry-catalog/research-gpui-desktop-framework/research-gpui-desktop-framework.md
  - _bmad-output/initiative-telemetry-catalog/adr-use-egui/adr-use-egui.md
  - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
  - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
after: []
risk: high
---

# Robot telemetry catalog and agent analysis

## Description

Build the next iteration of bigdata in Hawk Scope: a catalog of robot telemetry organized by matches and practice sessions, with direct SQL access and agent-driven analysis through Claude Code and Codex. The prior project supplies reference implementations; its roadmap is not automatically inherited.

## Outcome

An FRC team member can find a robot's session and obtain a data-backed answer through SQL or either supported agent, including across column renames within a season.

## Requirements

- R1 (intent: Product goal; user scope update 2026-11-11): Import WPILog as the primary format and .hoot; sessions may contain multiple logs and require no WPILog. Report per-file outcomes. REV support is deferred indefinitely.
- R2 (intent: Product goal; Clarifications; architecture AD-2): Users create named, season-specific robot identities, with team number as metadata; practice robots or substantially different configurations can have separate identities in one season. Select a robot at import, defaulting to the newest created. Organize telemetry by that identity and match or practice session; one practice WPILog establishes one practice session, with contributing source files identifiable.
- R3 (intent: Product goal): Browse a catalog of matches and practice sessions, select an entry, and inspect its available telemetry and identifying metadata.
- R4 (intent: Product goal): Execute direct SQL against selected sessions, individual robots, and collections of sessions; results retain enough context to identify the contributing robot and session.
- R5 (intent: Product goal): Provide a CLI that lets users and agents discover the catalog and schema, ingest telemetry, and query data without requiring the desktop UI.
- R6 (intent: Approved agent-first analysis replan): Provide working skills for both Claude Code and Codex to discover local telemetry, inspect schemas and answer general, match-specific and robot-specific questions through executed queries with source context. Verify both agents against small known-result fixtures, without desktop selection or invented results.
- R7 (intent: Schema): Scope schema groups, field identities, descriptions, and query resolution to their robot; identical names on different robots must not silently identify the same signal.
- R8 (intent: Schema; Clarifications; UX deferred scope: Robot-scoped field mappings): Support robot-scoped column renames through desktop and CLI/agents so queries address the same signal across sessions before and after a rename. A change in meaning, unit, or type is a distinct column, not a mapping. Verify shared mappings, incompatible-field rejection and conflict handling without overwriting concurrent edits; semantic conversion and generalized schema versioning are out of scope.
- R9 (intent: Approved first-release scope): Use Hawk Scope as the product name consistently across the desktop application, CLI documentation, and Claude Code/Codex skills.
- R10 (user UX correction 2026-11-11; DESIGN: Layout & Spacing; EXPERIENCE: Information Architecture): Deliver a compact desktop using standard egui components. The current slice has fixed Catalog/SQL views, a searchable session list with adjacent session/field inspection, one temporary SQL buffer and nonmodal single-file import with robot creation inside its selector. Users can query any catalog data; selection changes only discovery until an explicit action prefills editable SQL. Remove duplicated navigation and decorative/explanatory chrome. Later capabilities retain their requirements without mandating the former explorer/tab shell. Verify offline journeys against the current UX companions.
- R11 (intent: Changes and continuity; Approved desktop framework): Use egui/eframe with egui_plot for the current iteration, following the GPUI evaluation and recorded tradeoffs. Preserve the evaluation evidence and validate the chosen stack on the agreed target platforms before release.
- R12 (intent: Approved first-release scope): First-release natural-language analysis runs in external Claude Code and Codex through the CLI and skills; it requires neither OpenRouter nor an in-app agent conversation.

- R13 (intent: Approved first-release scope; UX deferred scope: Charts; intent: Approved agent-first analysis replan): Deferred beyond this increment in Epic 4: provide native line, scatter and bar query-result charts with hover values, zoom/pan and series toggles. Preserve labels and robot/session context, saved chart restoration, and table fallback with explicit configuration repair when result columns become incompatible. HTML report charts are separately required by R31.
- R14 (intent: Approved agent-first analysis replan; UX deferred scope: Execution history): Epic 5 provides searchable execution history for desktop users and both supported agents, separate from saved analyses and report files. Show execution identity, SQL, time, duration, outcome and robot/session/source context, with starting-view identity when available. Open as new draft never executes; explicit rerun uses current inputs and creates a new execution without altering the original. Verify successful, failed, cancelled and interrupted runs, safe persistence failure handling, search and both reuse actions. History promises neither stored result snapshots nor identical reruns and does not require saved-analysis APIs.
- R15 (intent: Approved Hoot grouping): Preserve source folder provenance and automatically group Hoot files from the same native run folder into one recording session under the selected robot, without requiring WPILog. Use match metadata to associate recordings with matches, retaining run identity; keep replay recordings separate. For older or flattened files suggest groups from filename and time evidence and use manual create/attach when evidence is ambiguous. Verify intact multi-bus, replay, and ambiguous flat-file cases before release.


- R17 (intent: Approved synchronization; UX deferred scope: Alignment and analytical views): Align recordings onto a shared session timeline while preserving raw timestamps. Prefer recorded clock anchors, then multiple shared state transitions; support shared-signal correlation and manual event/offset candidates through CLI/agents with offline before/after HTML overlay preview and explicit application of the reviewed candidate. Desktop shows alignment status/warnings only. Expose offset, method and measured uncertainty or unknown to users, SQL and agents. Verify stale-candidate rejection, staggered starts, repeated enable cycles and reset boundaries; do not present ambiguous clocks as synchronized or forward-fill across unestablished continuity.

- R18 (intent: Approved first-release scope): Support builds and delivery for Windows x64, Linux x64 and Apple Silicon macOS. Define and maintain the build matrix early. Verify Windows incrementally; Linux/macOS launch, CLI and packaging verification are release-preparation checks, not story or epic-development gates.

- R19 (architecture AD-7; intent: Approved agent-first analysis replan): After the first working agent-query/report path, persist reusable domain knowledge with source and applicability such as season and robot. Both Claude Code and Codex discover, save and refine it through the CLI across conversations without requiring an explicit remember-this command. Verify later recall, exclusion from inapplicable contexts and conflict-safe refinement; inference is not automatically user-confirmed fact. Analyses remain open-ended.
- R20 (architecture AD-3): Retain application-managed copies of original imported log bytes and contributing-file/source-folder provenance without removing external originals. Derived telemetry can be regenerated without access to the original external paths, while mappings and alignment corrections remain separate interpretation metadata.
- R21 (architecture AD-1, AD-6, AD-8): Local import and analysis work offline with the desktop and external agent CLI usable concurrently. Every running query retains its starting view of telemetry membership, schema/field identities, field mappings and alignment; completed imports and edits become visible to subsequent queries. Verify concurrent desktop/CLI work while those inputs change.
- R22 (architecture AD-5): Offer raw observations/source timestamps and robot-scoped, aligned analytical views with last-known-value carry-forward within established continuity. Default views are sample-driven without mandatory per-loop or uniform resampling; explicit sampling remains query logic. Verify both raw access and analytical results at recording/reset boundaries under R17.

- R23 (user architecture review; AD-8): Required follow-on after the offline first release: a small team of analysts can access shared cloud-hosted telemetry and initially execute queries on their own machines. Preserve offline import and analysis for locally available inputs. Verify two analyst machines can discover and query the same published sessions with consistent interpretation; define the supported analyst count and workload before implementation. DuckLake or similar on S3-compatible storage is a candidate direction, not a selected backend/provider.
- R24 (user architecture review; AD-10): Required follow-on after the offline first release: an analyst can hand over an analysis through a browser link that a teammate can open, read and interact with, then copy and extend. Support explanatory context accompanying the analysis. Verify the recipient workflow with an analysis from another analyst. Settle context/provenance and rerun guarantees before implementation; marimo and native embedding remain candidates.

- R25 (UX deferred scope: Execution history / Practice metadata; Flow 1): Users can rename and tag practice sessions after import from session details and find them through catalog search. Competition matches do not expose these edits. Verify names/tags persist while stable session identity and original provenance remain intact.

- R26 (UX deferred scope: Saved analyses; intent: Approved agent-first analysis replan): Deferred beyond this increment in Epic 4: explicitly save named analyses containing SQL plus chart type, axes and series. Running alone records execution history without changing saved configuration. Preserve unsaved indicators, Save/Discard/Cancel on close, fresh rerun results and no automatic execution or widening of filters after import. Failed/conflicting saves retain edits and never overwrite another version.

- R27 (UX deferred scope: Knowledge and agent skills): Provide an on-demand read-only desktop knowledge viewer, showing source, robot/season applicability and inferred versus confirmed status. Verify empty/filter/error distinctions and that knowledge maintenance remains available through CLI/agents rather than desktop editing. Presentation is refined in epic 5; the former Advanced sidebar placement is not binding.

- R28 (UX deferred scope: Hoot and mixed batches): Review the whole batch grouping before import, distinguish decisions from ready and excluded files, and resolve ambiguous attachments explicitly. Skip exact duplicates, retain committed successes on partial failure/cancellation, report per-file outcomes and retry failures. Verify robot creation returns to the preserved pending batch and that disk exhaustion never publishes an incomplete file as successfully imported.

- R29 (EXPERIENCE: State Patterns; intent: Approved agent-first analysis replan): Preserve existing desktop SQL and unsaved edits on failure or conflict; never silently overwrite another version. Query cancellation retains SQL/configuration and clearly labels previous results with their own execution context. Rerun after input changes is explicit; empty/loading/error and retry remain distinct. Epic 5 preserves these protections and applies them from the first new history/knowledge write or report creation, including concurrent desktop/CLI work under R21. Only saved-workspace-specific controls wait with R26.

- R30 (UX deferred scope: Practice metadata and managed storage): Show total managed storage size and let users locate managed data on disk. Verify folder opening and a copyable path with retry when the system file browser cannot open it. These details do not require a permanent storage footer; Story 2.1 exposes existing path information in a secondary menu.

- R31 (intent: Approved agent-first analysis replan): Both agents generate self-contained HTML reports with embedded data/assets, explanations, charts, executed SQL, creation time and robot/session/source context. Reports are ordinary user-managed files in one consistent output folder, opened in the browser; every new report run creates a new file and opening never queries again. Verify offline opening after moving the file, truthful typed values/limits/continuity/context, no external asset dependency, no overwrite and recoverable write failure. No report database, report browser UI, embedded webview, notebook runtime or cloud sync is included.

- R32 (research-readable-sql: Bounded implementation sequence and acceptance; user 2026-11-16): Desktop, CLI and both agents expose readable, editable SQL for signal inspection, exact session selection, session comparison and equivalent field renames. Verify meaningful relations, columns and stable readable predicates; preserve result correctness, robot isolation, legacy SQL/discovery and exact history text.

- R33 (external-ducklake-contract: Scope; user 2026-11-16): External DuckDB clients can attach read-only directly to the local DuckLake library and discover and query readable raw and analytical views without Hawk Scope registration code. Verify fresh-process parity and atomic publication/updates, concurrent readers, explicit upgrades, backup/restore, regeneration and recovery without weakening existing interpretation or reader safety.

## Constraints

- (intent: Changes and continuity; Clarifications; architecture AD-9; user refinement 2026-11-10): Use the prior disk organization, input processing, CLI and skills as reference directions, without requiring backward compatibility or migration. DuckLake is the selected starting storage backend, queried through DuckDB. Reuse the completed comparison with plain Parquet as evidence; no parallel backend implementation is required. Use the accepted one-local-catalog SQLite-WAL topology and durable-record placement in architecture AD-9. Settle physical schema and shared publication/query implementation contracts before production persistence implementation; native packaging, recovery and cleanup still require validation.
- (intent: Clarifications): Deliver a local desktop application plus headless CLI, preferably in one binary; the shared binary is a preference rather than a release gate.
- (intent: Product goal): Treat ../bigdata as reference material, not a binding specification; the user's new direction takes precedence.
- (intent: Approved synchronization): First iteration uses session_time_us = source_time_us + offset_us, with WPILog as reference when present and another recording otherwise. Drift correction is deferred; independent file-start zeroing is not synchronization.

- (architecture AD-1, AD-8): Desktop and CLI share application rules, with GUI dependencies excluded from core builds. Establish stable entity identities and internal change tracking suitable for later synchronization; user-facing revision management is not required.

## Done when

- Representative mixed-log sessions and sessions without WPILog appear under the selected robot and are queryable; import defaults to the newest created robot, and one practice WPILog establishes one practice session. Real Hoot captures verify run-folder grouping, separate replay recordings, and manual fallback. (R1-R3, R15).
- Direct SQL and the headless CLI return verifiable results for one session and a collection of sessions; paired recordings verify offsets, fallbacks, raw timestamp preservation, visible uncertainty, and safe recording/reset boundaries (R4-R5, R17).
- Both Claude Code and Codex answer agreed general, match-specific, and robot-specific questions using discovered schema and executed queries; they can recall and refine saved scoped knowledge across conversations, find prior SQL through searchable history, and avoid applying knowledge outside its scope (R6, R14, R19).
- Fixtures demonstrate robot isolation, querying a signal across a rename, and keeping changes in meaning, unit, or type as distinct columns (R7-R8).
- Hawk Scope desktop and CLI builds are delivered and verified on Windows, Linux, and macOS, with a documented GPUI/egui decision, offline HTML reports and query-history rerun working (R9-R11, R14, R18, R31).
- External Claude Code/Codex analysis operates through the CLI and skills without OpenRouter or in-app chat. Retained logs support regeneration with external source paths unavailable; offline concurrent desktop/CLI queries retain consistent starting inputs while subsequent queries see completed changes. Raw and sample-driven analytical views preserve R17 boundaries (R12, R20-R22).

First-release completion covers active R1-R12, R14-R15, R17-R22, R25 and R27-R31. R13/R26 are deferred in Epic 4; R16 remains indefinitely deferred. Follow-on completion additionally requires two analysts accessing shared cloud sessions (R23), and a recipient opening, interacting with, copying and extending a shared analysis with explanatory context (R24).

- Accepted UX journeys demonstrate practice naming/search, self-contained report creation/opening, separate execution-history reuse, sourced read-only knowledge, whole-batch review, retained partial imports, conflict/cancellation recovery and managed-path access (R25, R27-R31; adopted DESIGN.md and EXPERIENCE.md as scoped by the 2026-11-14 decision).

- The next readable SQL increment passes the four task journeys on desktop, CLI and both agents, exact legacy-result comparisons and installed Windows acceptance (R32).

- Direct read-only DuckDB attachment discovers and queries durable raw/analytical views without application registration; lifecycle, upgrade and recovery checks pass in fresh external processes (R33).

## Boundaries

- Touch points: Epic 2 owns catalog/import/storage lifecycle and base CLI; Epic 3 owns query/interpretation/snapshot contracts; Epic 5 owns agent consumers, reports, history, knowledge and active R29 recovery. Deferred Epic 4 consumes these contracts if reactivated. No active consumer requires its saved-analysis schema.

- Included: ingestion, session and robot catalog, robot-scoped column renames, direct SQL, CLI, agent skills, product rename, and desktop redesign.
- Included in the first release: agent-generated self-contained HTML reports, searchable query history, persistent scoped agent-maintained knowledge, retained original logs, offline concurrent desktop/CLI operation, and raw plus sample-driven analytical views. Simple or provisional presentation is acceptable (R14, R19-R22, R31).
- Out of scope for the first release: in-app agent chat and OpenRouter integration; Claude Code and Codex run externally.
- Included: R31 offline HTML reports in Epic 5. Deferred in Epic 4: R13 native chart editing and R26 saved SQL/chart workspace. No report database, report browser UI, webview, notebook runtime or cloud sync in this increment.
- Required follow-on delivery: shared cloud data for a small analyst team with initial analyst-local query execution (R23), and browser-link analysis sharing with context and copy/extend behavior (R24). Team synchronization, web application and shared MCP access remain later delivery, including offline knowledge/mapping edits that merge when compatible or are flagged. First-release identity/change tracking must support that direction; no sync engine, cloud provider or user-facing revision workflow is selected (architecture AD-8–AD-10).
- Out of scope: autonomous anomaly detection and a general-purpose built-in model-provider platform.
- Out of scope: migration and backward compatibility with bigdata; automatic semantic/unit/type conversions and generalized schema versioning.
- Out of scope: all REVLOG support, deferred indefinitely by the user on 2026-11-11; no REV decoder or version-specific workflow is required.
- Deferred: clock drift correction; first-iteration synchronization uses constant offsets.
- Candidate end-to-end demonstration: import two sessions from one robot across a column rename, find both in the catalog, and answer the same comparison through SQL and an external agent. This is a proposed demonstration, not an approved build order.

## References

- decision — _bmad-output/initiative-telemetry-catalog/adr-use-egui/adr-use-egui.md, accepted framework choice and consequences.
- research — _bmad-output/initiative-telemetry-catalog/research-gpui-desktop-framework/research-gpui-desktop-framework.md, historical framework evaluation and proposed prototype.
- intent — _bmad-output/initiative-telemetry-catalog/intent.md, Product goal, Schema, Changes and continuity.
- implementation context — ../bigdata/src/ingestion.rs, existing WPILog processing and robot/event/match Parquet layout.
- implementation context — ../bigdata/src/db.rs and ../bigdata/src/query.rs, current robot-scoped field identity, raw and alias/group views, and query resolution.
- implementation context — ../bigdata/skills/bigdata/SKILL.md, existing CLI discovery and analysis workflows.

- architecture - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md, adopted AD-1 through AD-12 and gated downstream decisions.
- research - _bmad-output/initiative-telemetry-catalog/research-telemetry-storage/research-telemetry-storage.md, storage candidate comparison rather than backend adoption.
- evidence - ../bigdata/docs/parquet-ducklake-agent-handoff.txt, completed detailed Windows storage analysis and four follow-up screening experiments; remaining cross-platform and offline-merge validation stays explicit.

- adopted UX - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md and _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, visual and behavioral contracts for the offline release.

- research — _bmad-output/initiative-telemetry-catalog/research-readable-sql/research-readable-sql.md, adopted readable SQL findings and acceptance.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/readable-sql-contract.md, additive naming and compatibility contract.

- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md, feasibility evidence, direct access and lifecycle acceptance.

## Notes

- Decision: 2026-11-16 - User requested planning for direct external DuckDB access. Add R33 under Epic 3 and schedule 3.13–3.16 after active 3.9, before unstarted 3.10–3.12. Preserve all built/done work and 3.9 scope, files and status. No implementation or library migration is authorized. The new contract supplements the local architecture; its app-only reader assumptions do not establish external-reader safety.


- Decision: 2026-11-16 - Prioritize R32 as the next additive offline increment, owned end to end by Epic 3 (3.8–3.12) before cloud follow-ons. Reuse Epic 5 agent/history/report implementations without rewriting their completed scope. Preserve 3.7 separately pending human acceptance and 5.6 done status; no production implementation is authorized. The new contract supplements AD-1/2/4/5/6/9/11/12 and current UX without changing those companions.


- Decision: 2026-11-14 - Approved agent-first replan: defer native charts and saved SQL/chart workspace in Epic 4, preserve their IDs and requirements, and remove Epic 4 from the active release dependency chain. Epic 5 consumes verified Epic 3 query contracts and owns both agent skills, ordinary self-contained HTML reports, searchable execution history and active recovery obligations; sourced knowledge follows the first working query/report path. Epics 6 and 7 remain cloud and browser-sharing follow-ons. No implementation is authorized.
- Decision: 2026-11-14 - Supersedes the 2026-11-05 native-chart first-release requirement, the 2026-11-10 serial order and Epic 4 history/recovery ownership, and the 2026-11-14 unapproved workspace proposal. Architecture AD-8 release scope, AD-9 ownership/placement wording, AD-11 saved-workspace timing and UX deferred-scope history ownership are superseded only to that extent. AD-1 through AD-6 and AD-12 safety remain binding. Reports are files, while history and knowledge remain durable catalog records. Adopted companions are preserved, not rewritten by this replan; a later bmad-architecture/bmad-ux reconciliation can update their presentation.

- Decision: 2026-11-09 - Cloud data access and analysis handoff are required follow-on capabilities under R23–R24, preserving offline first-release scope. Initial queries run on analyst machines. Marimo may provide richer analysis and sharing; embedding feasibility is under research, and existing desktop/basic-chart requirements remain intact.

- Decision: 2026-11-06 — User chose to keep egui for now: egui/eframe with egui_plot. The framework choice is settled for this iteration; UI design and three-platform implementation verification remain required. Current GPUI code is experimental evidence, not the selected production stack.

- Assumption: The current hawk-scope repository is the implementation destination.
- Decision: 2026-11-10 - Initial supported platform targets are Windows x64, Linux x64 and Apple Silicon macOS (ARM64). Intel macOS and Windows ARM are outside the initial supported target matrix. Epic 2 owns platform setup; later epics inherit this matrix and the development platform verification policy below.
- Open question: Which minimum OS versions and build hosts/toolchains define the approved three-target build matrix? Evaluate native CI runners and cross-compilation during framework and architecture work; prototype CI is evidence, not completed production verification.
- Open question: What alignment-error thresholds distinguish established, estimated, and unknown synchronization? Validate on paired recordings; the offset-only policy is settled by R17.
- Decision: 2026-11-10 - User expects several seasons of telemetry and confirmed roughly 10 GB as the initial total uploaded cloud-storage footprint, motivated by the desired Cloudflare free-tier footprint. Local storage may be larger for retained originals, derived telemetry and temporary query files. This is a planning target, not a hard application capacity limit or cloud provider/backend adoption. Provider allowances have not been verified as part of this decision.
- Open question: Define representative sample logs, session counts, local disk requirements and performance budgets for the several-season workload, using roughly 10 GB total uploaded cloud storage as the initial capacity target. Which artifacts are uploaded remains part of follow-on publication design. Native line/scatter/bar, hover, zoom/pan and series toggles remain deferred under R13; report limits are settled during 5.7 refinement.
- Decision: 2026-11-14 - R31 settles this increment on self-contained HTML files; native script-defined panels remain outside scope.
- Decision: 2026-11-09 - Current bigdata review supersedes the earlier global-group source-conflict note: robot-scoped raw and alias/group views now exist. Preserve the conceptual raw-plus-forward-filled model under R22, with R17 continuity safeguards; the prior implementation is reference evidence, not a binding contract.
- Decision: 2026-11-05 — User direction takes precedence over the previous project's design and roadmap; GPUI is to be evaluated, not preselected.
- Decision: 2026-11-05 — Sessions can contain multiple logs and require no WPILog. Users create robots and select one at import, defaulting to the newest created. A practice WPILog establishes one practice session; Hoot/REV practice grouping remains unsettled.
- Decision: 2026-11-05 — Evolution means column renames only. Meaning, unit, or type changes are distinct columns; the earlier proposed semantic-history scope is rejected.
- Decision: 2026-11-05 — No migration or backward compatibility is needed because bigdata never shipped. Delivery is local desktop plus CLI, ideally in one binary.
- Decision: 2026-11-05 — Hoot grouping now follows R15, superseding the earlier unresolved Hoot practice-grouping note. A native run is the default recording-session boundary, not each enable/disable cycle. Real multi-bus fixtures are still needed to validate inference.
- Decision: 2026-11-05 — REV grouping follows R16 and REVLOG support is version 2 only, superseding the earlier unresolved REV grouping notes. Clock alignment remains separate.
- Decision: 2026-11-05 — First-iteration clock alignment follows R17 with constant offsets, clock anchors preferred, and transition/correlation/manual fallbacks approved. Drift correction is deferred. Hoot RobotTimestamp values normally share the same-boot roboRIO FPGA clock after seconds-to-microseconds conversion; Phoenix record timestamps still require the derived offset. Overridden/replay clocks are not assumed equivalent.

- Decision: 2026-11-05 — Name confirmed as Hawk Scope. Windows/Linux/macOS builds are required from the start. First-release agents run externally in Claude Code/Codex, and basic charts and query history are included. Simple or provisional UI is acceptable; advanced visualization remains exploratory.

- Decision: 2026-11-09 - Adopted architecture AD-1 through AD-9; storage selection stays open. Completed storage experiments are evidence to reuse, not work to repeat by default. Team synchronization, web and shared MCP are later delivery, superseding the earlier blanket cloud exclusion.
- Decision: 2026-11-10 - User selected DuckLake as the starting storage backend, superseding the earlier open backend selection. This does not select a cloud provider, remote catalog, dependency version or physical table layout, and does not establish production readiness.
- Decision: 2026-11-10 - User selected SQLite in WAL mode as the local DuckLake catalog after comparing SQLite, embedded DuckDB and Quack. Shared-cloud catalog selection remains with epic 6. Verify the packaged SQLite WAL-reset fix, actual WAL activation, concurrent desktop/CLI access and recovery; no local Quack service is required for catalog sharing.
- Decision: 2026-11-10 - Local catalog organization and durable-record placement are settled by architecture AD-9: one SQLite-WAL-backed DuckLake catalog across robots/seasons, with telemetry, interpretation, knowledge, saved analyses and query history; transient UI preferences are separate. SQL selects participating data and analysis SQL is read-only across adapters; persistent mutations use shared core operations.
- Open question: What physical schemas, identity/revision encodings and process/publication/reader-retention mechanisms implement the settled local catalog and shared snapshot guarantees? Resolve before dependent persistence implementation and define remaining cross-platform, recovery and cleanup acceptance criteria.
- Open question: What shared query contract defines tie ordering, alias collisions, staleness, value provenance and continuity detection before query implementation? AD-4 through AD-6 bind all interfaces.
- Open question: What knowledge representation and applicability matching, and what searchable-history interface, should be shared by desktop and agent CLI? Settle before knowledge/history implementation.

- Decision: 2026-11-10 - Adopted UX handoff; R8/R10/R13/R14/R17 refined and R25-R30 added without renumbering prior requirements. History remains outside Analysis. Native verification and implementation gates remain explicit.

- Decision: 2026-11-10 - User approved the six outcome epics and serial order. Active epic IDs 2-7 preserve historical root ID 1. Opening epic owns platform/storage/raw-query/CLI contract gates and the real WPILog tracer; follow-on R23-R24 remain later delivery. Epic envelopes are unrefined and no production builds started. Historical GPUI spike moved to _bmad-output/backlog with its built/review state intact.

## Deferred REV support

User decision, 2026-11-11: REV is deferred indefinitely and is not required for any currently planned release or cloud follow-on. Earlier REV-specific architecture/UX rules apply only if this scope is explicitly reactivated. The following ID is reserved, not an active requirement:

Deferred R16 (intent: Approved REV grouping and format): Associate REVLOG v2 recordings with the selected robot and matching event/match using available match metadata, preserving individual recordings. Without match metadata, default to one practice session per file. Suggest attachment to existing WPILog/Hoot sessions from timestamp and metadata evidence; provide manual create/attach for ambiguity. Never group solely by shared directory. Verify match, standalone practice, suggested attachment, and ambiguous cases.

Fixture direction: use existing Desktop/Downloads recordings, prioritizing paired Hoot/WPILog sets; see tickets/epic-local-catalog/architecture-local-catalog/fixture-candidates.md.

## Development platform verification policy

User decision, 2026-11-11: Windows x64 is the incremental development and story-acceptance target throughout the project. Linux x64 and Apple Silicon macOS remain supported build and delivery targets. Maintain portable implementation and their build/package definitions, but do not require Linux/macOS builds, runtime tests, native human journeys, clean-host packaging checks or platform evidence to complete individual stories, epic handoffs or other development increments.

Verify Linux/macOS during release preparation before distributing a release that claims support for those platforms. Missing Linux/macOS evidence is deferred release work, not a development blocker and not a claimed pass. This policy supersedes earlier opening-increment, per-story and per-epic three-platform gates, including those in historical research/reviews. Windows functional, safety, review and applicable native/manual checks remain in force. This changes verification timing, not supported platforms or data-safety requirements.

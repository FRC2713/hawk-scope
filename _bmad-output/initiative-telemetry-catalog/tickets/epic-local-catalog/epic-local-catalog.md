---
type: epic
title: "Import and find telemetry offline"
parent: initiative-telemetry-catalog
covers: ["R1", "R2", "R3", "R5", "R9", "R10", "R11", "R15", "R18", "R20", "R25", "R28", "R30"]
sources: ["_bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md"]
companions: ["_bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md", "_bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md", "_bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md"]
after: []
refined: false
risk: high
---

# Import and find telemetry offline

## Description

Owns opening shared storage/platform/raw-query/CLI contracts, core robot/import/discovery and egui catalog shell; delivers retained-source regeneration and lifecycle acceptance. Supplies robot-isolated committed publication and raw-query APIs to epic-trusted-analysis.

## Outcome

An analyst can import and find real robot telemetry offline through the installed desktop and CLI.

## Requirements

- R1 (parent R1): Import WPILog and Hoot, including sessions without WPILog and sessions with multiple logs; verify real supported fixtures and per-file outcomes. REV support is deferred indefinitely.
- R2 (parent R2): Create and select named, season-specific robot identities, with optional team-number metadata and distinct practice/configuration identities; default import to the newest created robot and preserve match/practice and contributing-file identity. Verify one practice WPILog creates one practice session and robot identity survives reopening.
- R3 (parent R3): Browse robots, matches and practice sessions and inspect their identifying metadata, contributing recordings and available fields; verify the same imported sessions and fields are discoverable after reopening through desktop and CLI.
- R4 (parent R5): Discover the catalog/schema, ingest logs and execute read-only raw SQL through a headless CLI using the same rules as desktop. Verify operation with the desktop closed and without internet, exact raw values/timestamps and robot/session/source attribution, and rejection of SQL writes without changing committed data.
- R5 (parent R9): Use Hawk Scope consistently in the delivered desktop, CLI help and CLI documentation; verify installed product names and user-facing command guidance. Agent-skill naming remains epic 5 delivery.
- R6 (parent R10; UX correction 2026-11-11): Deliver the compact egui catalog with searchable sessions and adjacent field inspection, fixed Catalog/SQL views, one temporary SQL buffer and contextual robot creation within nonmodal import. Verify offline journeys and that only explicit selection actions prefill editable SQL without restricting catalog access. Full batch workflows and analysis composition remain their later stories; the former explorer/tab shell is superseded.
- R7 (parent R11): Preserve the GPUI evaluation evidence and validate the selected native desktop framework for development increments on Windows x64, with Linux/macOS validation deferred to release preparation; verify native launch and catalog interactions without treating prototype or HTML mock results as production acceptance.
- R8 (parent R15): Import Hoot native run folders as recordings under the selected robot, preserving folder/run provenance and multi-bus membership; use match metadata without merging replay recordings. Verify intact multi-bus, replay and flat/ambiguous fixtures, including suggested grouping and explicit manual create/attach without WPILog.
- R10 (parent R18): Build and deliver the offline catalog for Windows x64, Linux x64 and Apple Silicon macOS with Windows verification from the opening increment. Linux/macOS installed desktop, CLI and packaging verification is release-preparation work and does not block story completion or the handoff to the next epic.
- R11 (parent R20): Retain managed copies of original log bytes and contributing-file/source-folder provenance without removing external originals; regenerate derived telemetry with external paths unavailable, preserving stable identities and separate interpretation metadata. Verify regenerated raw observations against retained-source fixtures.
- R12 (parent R25): Rename and tag practice sessions after import through session details and find them through catalog search; verify persistence across reopening, unchanged session identity/provenance and absence of equivalent editing for competition matches.
- R13 (parent R28; local architecture LC-5, LC-10): Review the whole import grouping before commitment, distinguishing decisions, ready and excluded files and preserving the pending batch through robot creation/cancellation. Skip identical contents already imported under the same robot regardless of filename/folder; cross-robot content matches require an explicit choice. Verify partial failure, cancellation, retry, disk exhaustion and concurrent duplicate imports preserve committed successes and never publish an unfinished import as successful.
- R14 (parent R30): Show total managed storage size and allow users to locate managed data; verify folder opening and a copyable actual path with retry when the system file browser fails, without implying the data is missing.
- R15 (parent R20; local architecture LC-8, LC-9): Recover the library from a consistent backup of retained originals and durable records, allowing derived telemetry to be regenerated; verify restore into a separate library with external originals unavailable and identities, provenance and record relationships preserved. Retain originals until explicit deletion and limit automatic cleanup to abandoned temporary files and obsolete derived files safe to reclaim; verify held readers, active operations and committed data survive cleanup. Later epics extend restore verification for their durable entities.

## Constraints

- (parent Constraints; architecture AD-1, AD-8): Desktop and CLI share offline application rules, with GUI dependencies excluded from core builds. Establish stable identities and change tracking suitable for follow-on synchronization; one binary is preferred, not required.
- (parent R11; architecture Delivery and Structural Seed): Use egui/eframe and the accepted egui_plot direction; GPUI and bigdata remain reference evidence, with no production adoption, backward compatibility or migration implied.
- (parent R7, R21, R29; architecture AD-2, AD-6, AD-12; local LC-4 through LC-6): Preserve robot-scoped identities/types and each running query's starting membership and interpretation. Commit related telemetry/interpretation/publication changes atomically, serialize final duplicate check/publication across desktop/CLI processes, preserve committed state on failure/conflict and resolve uncertain commit outcomes before retry. These foundations apply from the tracer; full interpretation and workspace recovery remain sibling acceptance.
- (local architecture LC-1, LC-2): SQL alone selects data through relations, predicates and joins, with no mandatory source selector or hidden filter. Enforce read-only analysis SQL in the shared query service, including indirect mutation paths; persistent changes use shared core operations.
- (architecture AD-9; local LC-3, LC-6, LC-7): Use one local DuckLake catalog across all robots/seasons, queried through DuckDB with a SQLite-WAL catalog. Durable application records belong in DuckLake application tables; transient UI preferences live separately. Verify actual WAL activation, the packaged SQLite WAL-reset fix and bounded contention/checkpoint/recovery behavior. No required local service or parallel storage backend is selected.
- (architecture AD-3; local LC-8, LC-9): Backup scope covers originals and all durable records at a consistent recovery point; it does not promise retained historical query results. Cleanup must protect committed state and active query/import/regeneration/backup work across processes, deferring reclamation when safety is unknown. Age, season changes and disk pressure do not authorize deletion of originals.
- (local architecture Delivery Constraints; UX Flow 1): Import files copied from another machine, typically after recording; no live-recording detection, stability waiting or changing-file deferral workflow is required. Apply format-specific decoding, including supported abrupt-power-loss endings; a missing clean recorder shutdown alone is not an import failure.
- (parent Constraints; architecture AD-4, AD-5): Preserve source timestamps, recording identity and reset boundaries for later interpretation. Grouping does not establish synchronization; analytical forward-fill, rename mapping and alignment are epic 3 features.
- (parent Notes; local architecture Delivery Constraints): Plan for several seasons and roughly 10 GB total uploaded cloud footprint, allowing larger local originals/derived/temporary storage. This is not a hard application limit or cloud-provider adoption; R23-R24 remain required follow-on work.

## Done when

- Real WPILog/Hoot fixtures, including sessions without WPILog, appear under the selected robot with expected recording/grouping boundaries, explicit ambiguity choices and source provenance (R1-R3, R8).
- Desktop and headless CLI discover the same fields and return expected read-only raw-query values offline; optional desktop selection does not restrict SQL access, and rejected writes leave committed data unchanged (R4, R6).
- Whole-batch review, robot creation/cancellation, duplicates, partial failure, retry, cancellation, disk exhaustion and concurrent publication preserve completed imports; held queries retain their starting inputs (R13; concurrency constraints).
- Practice names/tags/search and managed size/folder access work after reopening; competition sessions retain their metadata rules (R12, R14).
- Managed originals regenerate expected telemetry with external paths unavailable; a consistent backup restores the library into a separate location, and cleanup preserves originals, durable records and active work (R11, R15).
- Installed Hawk Scope packages launch offline and pass core CLI checks on Windows x64, Linux x64 and Apple Silicon macOS; this is a release-delivery condition, not an incremental epic handoff gate. Windows native verification and retained framework evidence support development acceptance (R5, R7, R10).

## Boundaries

- Included: the parent requirements listed in covers, limited to the ownership portions stated in Description and the approved delivery plan.
- Shared contracts: use architecture AD-1 through AD-12 and the adopted UX; this epic does not independently choose incompatible storage/query/mutation semantics.
- Excluded: cloud publication, browser analysis sharing, in-app agent chat and production reuse of the GPUI prototype as the selected UI.
- Cross-cutting contributions: initial robot isolation (parent R7), committed publication/query lifetime (parent R21) and failure retention (parent R29); full interpretation and workspace acceptance are owned by later epics. Historical GPUI spike is evidence only and remains in backlog.

## References

- parent - _bmad-output/initiative-telemetry-catalog/initiative-telemetry-catalog.md, owned Requirements and Constraints.
- companion - _bmad-output/initiative-telemetry-catalog/architecture-telemetry-catalog/architecture-telemetry-catalog.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md
- companion - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md
- architecture - _bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md, accepted LC-1 through LC-10 and Delivery Constraints; remaining integration contract and review are draft.
- plan - _bmad-output/initiative-telemetry-catalog/delivery-plan/implementation-plan.md, approved outcome/order and proposed story sequence.

## Notes

- Decision: 2026-11-10 - User approved the six-epic split and serial delivery order. This envelope is unrefined; no implementation has started.
- Decision: 2026-11-10 - Opening platform/tracer: one real WPILog through egui/core/storage/CLI, after shared prerequisite contracts are adopted.
- Decision: 2026-11-10 - DuckLake is selected by the user under parent architecture AD-9. Catalog topology and integration contracts remain to be refined; historical experiments do not establish production readiness.
- Decision: 2026-11-10 - User selected SQLite-WAL as the local DuckLake catalog; remote catalog selection remains with epic 6. Local catalog research is recorded in architecture-local-catalog/catalog-backend-research.md and the ongoing contract in architecture-local-catalog/architecture-local-catalog.md.
- Decision: 2026-11-10 - User approved one local DuckLake catalog spanning all robots and seasons, preserving explicit robot identity and interpretation isolation. Physical table/schema layout remains open. Telemetry/interpretation share a transaction boundary; imports prepare concurrently with serialized final duplicate checking/publication, as recorded in the local architecture draft.
- Decision: 2026-11-10 - User approved knowledge, saved SQL/chart analyses and query history in the same DuckLake catalog, with transient UI preferences stored separately. This establishes storage placement; feature delivery remains with the analysis and knowledge epics. See local architecture LC-7.
- Decision: 2026-11-10 - User approved backup scope covering retained originals and all durable library records, with derived telemetry regenerable. Verify a consistent restore with external originals unavailable and preserved identities/interpretation. Epic 2 establishes the lifecycle contract; later analysis and knowledge epics extend verification for their records. See local architecture LC-8.
- Decision: 2026-11-10 - User approved retaining originals until explicit deletion; automatic cleanup is limited to abandoned temporary files and obsolete derived files no running query needs. LC-9 requires cross-process safety and preservation of committed state and active operations.
- Decision: 2026-11-10 - User approved identical file contents within the same robot as duplicates regardless of filename/folder. Identical contents assigned to another robot require an explicit choice, with no silent skip or reassignment. LC-10 defines the shared review/publication rule.
- Decision: 2026-11-10 - User rejected special handling for files still being recorded. Imports normally use files copied from another machine after recording. No live-recording detection or stability waiting is required; apply format-specific decoding, including supported abrupt-power-loss endings, and ordinary import failure/publication rules.
- Open question: Before the production tracer: finalize and review the shared physical schema, identity/revision/change-tracking encoding, retained-source staging/durability, cross-process publication/uncertain-commit recovery and active-reader retention contracts; select bounded wait/checkpoint behavior. Accepted LC-3 through LC-7 settle engine, catalog count, record placement and atomicity rather than these mechanisms.
- Open question: Before the production tracer: settle raw-query relations/columns and exact timestamp/identifier representation, read-only enforcement and the structured CLI operation/result/error contract. SQL data selection and mutation authority are settled by LC-1 and LC-2; analytical sampling/alignment extensions belong to epic 3.
- Open question: For Windows development acceptance, identify minimum OS versions, compatible dependency pins, build hosts/runners, real log fixtures and expected results, and workload/build/package/launch budgets. Resolve Linux/macOS executable acceptance evidence during release preparation. Historical experiments may satisfy individual checks only where their evidence matches.
- Open question: Before dependent import/lifecycle stories: settle content fingerprint encoding and explicit cross-robot resolution choices, archive layout, regeneration/version compatibility, backup format/consistency/destination/scheduling, explicit deletion semantics, cleanup tracking/scheduling, upgrades and diagnostic policy. LC-8 through LC-10 settle the behavior these mechanisms must preserve.
- Planning: The revised breakdown proposes 10 active stories: opening WPILog tracer, concurrency/recovery core, Hoot, batch workflow, discovery/practice/storage visibility, regeneration, backup/restore, lifecycle operations, cleanup-only sweep and integrated release. This is a draft for review; shared contract gates prevent implementation start.
- Risk: High because publication, retention or restore defects can lose source evidence or corrupt interpretation. Beyond individual story checks, exercise interrupted publication and restore/cleanup with active readers across desktop/CLI processes.
- Refinement state: Requirements are consolidated; refined remains false until the remaining shared contracts and local architecture review are resolved. No production implementation has started.

## Deferred REV support

User decision, 2026-11-11: REV is deferred indefinitely and is not required for any currently planned release or cloud follow-on. Earlier REV-specific architecture/UX rules apply only if this scope is explicitly reactivated. The following ID is reserved, not an active requirement:

Deferred R9 (parent R16): Import REVLOG v2 with event/match association when metadata permits, otherwise one practice session per file; suggest WPILog/Hoot attachment from time/metadata evidence and require explicit create/attach for ambiguity. Verify standalone, matched, suggested and ambiguous cases while preserving individual recordings and never grouping solely by directory.

Fixture direction: use existing Desktop/Downloads recordings, prioritizing paired Hoot/WPILog sets; see architecture-local-catalog/fixture-candidates.md.

- Decision: Story 2.1 finalized at user request and ready for development planning. Remaining concrete DDL/runtime/packaging choices are implementation-plan work under accepted invariants, not additional product approvals. Later story gates remain. Full epic refinement is not claimed.

Decision, 2026-11-11: apply the initiative development platform verification policy across all stories and epic handoffs. Linux/macOS evidence cannot block incremental development; both remain supported release targets.

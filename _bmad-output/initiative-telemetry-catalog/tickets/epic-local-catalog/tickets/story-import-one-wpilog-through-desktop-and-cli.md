---
id: 1
type: story
title: "Import one WPILog through desktop and CLI"
parent: epic-local-catalog
covers: [R1, R2, R3, R4, R5, R6, R7, R10, R11, R13]
after: []
refined: true
hitl: true
risk: high
---

# Import one WPILog through desktop and CLI

## Description

Deliver the first working WPILog import-to-query slice through the shared application core, an egui desktop shell and a headless CLI. Retain originals and publish queryable observations in DuckLake with a SQLite-WAL catalog. This is the production foundation; preserve the historical GPUI experiment as evidence.

## Requirements

1. **Robot and session identity** (R1, R2, R3)
   **Given** an empty library and the selected real Q5 and practice fixtures,
   **When** the user creates/selects a named season-specific robot and imports a file,
   **Then** the source belongs to that explicit robot, Q5 is discoverable with recorded event/match metadata, and the practice file creates one practice session.
   **And** optional team metadata does not replace robot identity; newest-created robot is the default, and reopening preserves IDs and associations.

2. **Faithful decoder integration** (R1, R4, R11)
   **Given** a pinned wpilog-polars build and its output for the same source bytes,
   **When** Hawk Scope imports and queries the file,
   **Then** observed values, types, timestamps, repeated/equal-time observations and source ordering agree with that output, without aggregation, forward-fill or automatic alignment.
   **And** custom values without supplied schemas retain payload bytes and declared type; supplied schemas are retained. Supported decoder tail behavior is honored without requiring a clean recorder shutdown or file-stability monitoring. A decoder error leaves the source unpublished with an actionable result.

3. **Retained originals and atomic publication** (R1, R4, R11, R13)
   **Given** an existing committed library,
   **When** an import succeeds or fails during preparation/publication,
   **Then** success exposes complete telemetry and source/provenance records together with a byte-identical managed original; external originals are untouched.
   **And** injected read/decode/write failures and cancellation leave previous imports usable and never expose a partial source as successful. An uncertain commit is reconciled from durable source identity before retry, or reported as indeterminate.

4. **Duplicate protection from the first write** (R1, R2, R13)
   **Given** content already committed under a robot,
   **When** the same bytes are imported from a renamed/relocated file,
   **Then** the operation skips that duplicate without adding data.
   **And** different content with the same filename remains eligible; a content match under another robot returns a required-choice outcome without publishing or reassigning it. Serialize the final fresh duplicate check and commit across processes. Full resolution UX and stress/recovery matrices belong to later stories.

5. **Shared discovery and raw SQL** (R3, R4, R6)
   **Given** committed data,
   **When** desktop or CLI lists robots, sessions, recordings, sources and fields or executes raw SQL,
   **Then** both expose the same identities, field bindings and values; CLI works with desktop closed and internet unavailable.
   **And** SQL alone selects data. Optional desktop selection may prefill editable SQL but introduces no hidden filter or required source selector. Missing identifiers and invalid SQL yield actionable errors.

6. **Enforced read-only query boundary** (R4; inherited LC-2)
   **Given** the packaged query runtime,
   **When** direct writes, schema changes, external writes or reachable indirect mutation paths are attempted through analysis SQL,
   **Then** they are rejected and managed data/schema remain unchanged; ordinary analytical reads still work.
   **And** enforcement is in the shared service, not a UI convention or first-keyword check. Verify relevant mutation helpers in the actual runtime and minimal enabled extensions. Do not claim a hostile-SQL sandbox.

7. **Consistent running queries** (R4, R13; inherited AD-6)
   **Given** a reader holding its starting snapshot,
   **When** another process publishes a distinct import,
   **Then** that reader retains its original rows and a subsequent query sees the new source.
   **And** lifecycle coordination prevents removal of files in use. Writer waits are bounded/cancellable, with an actionable busy result; no daemon is required. A two-process integration check proves exclusion and snapshot behavior.

8. **Usable desktop and exact CLI results** (R4, R5, R6, R7)
   **Given** the installed Hawk Scope application,
   **When** a user imports one file, browses its fields and runs a raw query,
   **Then** the desktop follows the 2026-11-11 compact egui design: fixed Catalog/SQL views, adjacent session/field inspection, one temporary SQL buffer, and nonmodal single-file import with robot creation inside its selector; it displays success, duplicate, failure, cancellation, timeout, indeterminate or required-choice outcomes accurately.
   **And** CLI discovery/import/query uses the same rules and versioned structured results; exact integers, binary/custom values, arrays and null remain distinguishable. Results have explicit truncation when a limit is reached; cancellation/timeouts are not empty success. Document commands and effective limits. GUI dependencies are excluded from a core/CLI build.

9. **SQLite-WAL and native baseline** (R7, R10)
   **Given** a fresh installation on Windows x64,
   **When** desktop and CLI run offline import, reopen, discovery and raw-query journeys,
   **Then** each uses the packaged DuckDB/DuckLake/SQLite combination, actual WAL mode is confirmed, the packaged SQLite WAL-reset fix is verified and shutdown releases resources cleanly.
   **And** exact dependency versions and tested OS/build environments are recorded. Missing Windows evidence remains incomplete story acceptance, not a claimed pass. Human step: verify native desktop launch and the import/browse/query journey on Windows. Linux/macOS remain supported targets, with their builds, runtime/native journeys and packaging verification deferred to release preparation; they do not gate this story.

## Boundaries

- Use the trusted wpilog-polars output as the reference. Decoder correctness and official-tool comparisons are outside this application's responsibility; synthetic fixtures supplement integration edge cases only.
- Use latest stable compatible dependencies and capture exact resolved builds; no further version-selection approval is required.
- Hoot integration is story 2.3. REV is deferred indefinitely.
- Full mixed-batch UI, explicit cross-robot resolution choices, regeneration, backup, cleanup operations and integrated release remain later stories. This story establishes their safe publication/read foundations.
- No mapping, clock alignment, chart composition, saved analyses/history, cloud service or browser sharing in this slice.
- The current UX spines supersede the earlier IDE shell and mocks. Robot creation commits independently of a later import; cancelling that import does not delete the robot. Catalog/field selection never changes SQL except through an explicit editable-prefill action. Preserve unexported user-authored SQL on replacement/exit; untouched generated SQL requires no discard prompt.
- Preserve historical GPUI evidence; no prototype-data migration or bigdata command compatibility is required.

## References

- parent - _bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/epic-local-catalog.md, Requirements and Constraints.
- architecture - _bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/architecture-local-catalog.md, LC-1 through LC-10.
- implementation seed - _bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/storage-contract-proposal.md.
- implementation seed - _bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/query-cli-contract-proposal.md.
- fixtures - _bmad-output/initiative-telemetry-catalog/tickets/epic-local-catalog/architecture-local-catalog/fixture-inspection.md, superseding decoder trust boundary.
- design - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/DESIGN.md.
- experience - _bmad-output/initiative-telemetry-catalog/ux-telemetry-catalog/EXPERIENCE.md, catalog/import and CLI journeys; REV-specific behavior is deferred.

## Notes

- Decision: User authorized finalization and entry to development. Product choices are settled; concrete DDL, package versions, locking primitives, command spelling and resource limits are implementation-plan decisions within the accepted invariants. The linked proposals are implementation seeds, not a claim that the full epic architecture is finalized.
- Risk: High because publication or query-boundary failures can corrupt or unexpectedly modify the library. Additional check: terminate a disposable import process near publication and verify reopen/retry preserves previously committed sources.
- Completion evidence: record automated results and separate native human checks. Do not mark complete while a required Windows or safety check is unverified. Deferred Linux/macOS release checks do not block story completion.

## Acceptance - 2026-11-11

**Complete and accepted.** Implementation `02108ef3d24ee0fe55b024409759404998fc0784` passed thorough review and automated verification, including both real fixture comparisons and installed Windows CLI checks. The user confirmed the human desktop journey, then confirmed the final Windows bundle check after receiving the remaining clean-host instructions. That final confirmation is user-reported evidence, recorded verbatim in the [implementation plan](story-import-one-wpilog-through-desktop-and-cli-plan.md). No required Story 2.1 work remains open; Linux/macOS verification stays with release preparation.

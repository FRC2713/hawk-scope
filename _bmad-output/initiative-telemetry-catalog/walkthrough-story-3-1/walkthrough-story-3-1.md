# Walkthrough: Query two sessions through one interpretation contract

Target: `e7632e172cb509a407bdb7733b308fa77a7f899a`

Review status: all seven blocks are accepted. Walkthrough is complete; local commit is authorized.


## 1. Intent — accepted

- [x] The story describes the change this way:

  > Extend the accepted 2.11 raw-query handoff with discoverable, robot-scoped sample-driven analytical queries through desktop and CLI, using known source/reference continuity and preserving raw observations. Supplies the query contract consumed by mappings and alignment.

  Source: [story Description](../tickets/epic-trusted-analysis/tickets/story-query-two-sessions-through-one-interpretation-contract.md#description).


## 2. Broad strokes — accepted

- [x] [Import reference publication](../../../src/core/import.rs#L850) declares a local source reference for supported WPILog 1.0 imports.
- [x] [Lazy analytical view preparation](../../../src/core/query.rs#L383) uses snapshot membership and preserves source order, reset segments, carried values, and origins.
- [x] [Shared field discovery](../../../src/core/storage.rs#L843) supplies the relation names and types.
- [x] [Desktop field details](../../../src/desktop/catalog.rs#L579) exposes technical details for the selected field.

## 3. Reference and lifecycle boundaries — accepted

- [x] The first supported WPILog 1.0 source committed in a session becomes its durable local reference ([import.rs](../../../src/core/import.rs#L850)). Segment 0 uses the source timestamp as session time, zero offset, and unknown uncertainty; other sources and reset segments have unknown placement ([query.rs](../../../src/core/query.rs#L436)). This establishes a reference convention; it does not synchronize clocks.
- [x] The reference survives reopen, regeneration, backup, and restore. Validation rejects duplicate, dangling, and unsupported reference declarations ([storage.rs](../../../src/core/storage.rs#L820), [backup.rs](../../../src/core/backup.rs#L288)).
- [x] The compatibility boundary is metadata schema 3 and archive format 2; older libraries and archives require recovery from original logs ([README](../../../README.md)).

## 4. Sample-driven carry and origins — accepted

- [x] Each supported observation becomes an event in source-sequence order, including equal timestamps and repeated values. A timestamp regression starts a new segment ([query.rs](../../../src/core/query.rs#L383)).
- [x] Carry is scoped by robot, session, recording, source, and segment. Each carried observation keeps its exact typed value and sequence/time origin, including payload nulls ([query.rs](../../../src/core/query.rs#L413)).
- [x] The windows run before user filters, so `WHERE time=20` can still use x=42 observed at time 10. The [interpretation tests](../../../tests/interpretation.rs) and [expected manifest](../../../tests/fixtures/interpretation-expected.json) provide reference points.

## 5. Discovery and desktop behavior — accepted

- [x] Shared field discovery supplies the exact raw and analytical relations, source-specific column, SQL type, and origin columns ([storage.rs](../../../src/core/storage.rs#L843)). The desktop’s Technical details section displays those identifiers ([catalog.rs](../../../src/desktop/catalog.rs#L579)).
- [x] Browsing catalog selections does not rewrite or rerun SQL. “Use in SQL” generates a raw query; if existing edits would be replaced, the app asks for confirmation ([catalog.rs](../../../src/desktop/catalog.rs#L558), [desktop.rs](../../../src/desktop.rs#L288)). SQL alone controls query selection.
- [x] After an edit or failed rerun, the previous result remains available with its existing result context and changed-SQL label ([query_ui.rs](../../../src/desktop/query_ui.rs#L204), [desktop tests](../../../src/desktop/tests.rs#L723)).
## 6. Independent oracle and verification coverage — accepted

- [x] Tiny named source fixtures explicitly list observations; a separately handwritten expected JSON fixes raw and analytical rows, origins, resets, and exact integer values ([interpretation_fixture.rs](../../../tests/common/interpretation_fixture.rs), [interpretation-expected.json](../../../tests/fixtures/interpretation-expected.json)).
- [x] The same oracle is checked through core, CLI, and desktop ([interpretation.rs](../../../tests/interpretation.rs), [cli.rs](../../../tests/cli.rs), [desktop tests](../../../src/desktop/tests.rs)).
- [x] Additional cases cover filtered predecessors, robot/source isolation, held snapshots across import, regeneration/reopen/restore, nested null/array/opaque preservation, failures/limits, and unsupported reference-version regression.
## 7. Periphery docs, verifier, and version notes — accepted

- [x] [README.md](../../../README.md) documents sample-driven analytical queries and schema/archive compatibility.
- [x] [docs/catalog-handoff.md](../../../docs/catalog-handoff.md) preserves historical Epic 2 evidence and records the story 3.1 contract and verification.
- [x] [verify-interpretation.ps1](../../../scripts/verify-interpretation.ps1) creates a disposable small fixture library, compares both manifests, and records per-command durations with 30-second process deadlines.
- [x] The [story plan](../tickets/epic-trusted-analysis/tickets/story-query-two-sessions-through-one-interpretation-contract-plan.md) records native screenshots, formal review triage, and verification.

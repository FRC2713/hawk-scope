---
type: codebase
topic: Readable SQL interfaces
decision: Schedule an additive native DuckDB query interface
source: Code, git history, planning records, sibling comparison, DuckDB documentation
status: complete
created: 2026-11-16
updated: 2026-11-16
commit: fe88d3051a5c08b8caa78f644bb951acd94815a6
validation: normal
claims: {verified: 7}
---

# Readable SQL for Hawk Scope

**Recommendation:** add robot-owned, meaningfully named DuckDB views with readable signal columns and robot/session predicates. Keep the existing ID-based views intact. Reuse the current mapping and analytical semantics; make desktop SQL, CLI discovery and agent instructions consume one shared description of the new interface. A custom SQL parser, query rewriting layer or name resolver is unnecessary.

The missing work is real: analytical views and signal aliases shipped in code, but ordinary desktop queries still use robot/session/source IDs and generated field columns. The diagnostics plan explicitly recorded robot/session-name SQL as an unresolved refinement gap; the subsequent contract specified exact ID-based discovery instead. This report recommends closing that gap, not reopening the analytical engine. [1][2][3][5]

Schedule three dependent stories: publish persistent names and raw views; publish analytical views; update desktop, CLI and agents. Sofia should adopt and schedule them after settling the shared naming contract. Preserve the pending 3.7 human acceptance. [5][13]

Code findings are pinned to **fe88d30**; sibling bigdata to **3ce7965**. Tests were inspected, not executed; “working syntax” below means supported by current code, not a claimed successful run against a user library.

## Current behavior and the planning gap

| Surface | Exists now | What still makes SQL difficult |
|---|---|---|
| Raw views | `memory.raw.robot_<32hex>`; sparse observations, typed `f_<field-id>` columns, six `_hs_` attribution columns; created lazily from referenced relations. | Neither relation nor field identifiers describe the data. `SELECT *` exposes internal columns. |
| Analytical views | `memory.analytical.robot_<32hex>`; generated fields plus mapped signal names/aliases, carry-forward, alignment and per-signal origin columns. | Robot/session selection remains ID-based; generated fields and extensive provenance remain visible. |
| Signal mappings | Robot-scoped canonical name and several aliases; explicit memberships, revision checks and type/unit/meaning validation. | Meaningful signal names require mappings; they do not name robots or sessions. |
| Desktop generators | Field preview uses raw relation, exact source filter, non-null samples and display name only as a SELECT alias. Session preview uses raw `SELECT *` and exact session ID. | A readable result heading does not make its expression, FROM or WHERE readable. Neither generator uses mapped analytical names. |
| CLI and agents | Catalog/schema discovery returns exact relations, field names, signal aliases and provenance. Guidance requires discovered bindings and explicit scope. | Users/agents must resolve labels to IDs, then carry those IDs into SQL. The detailed contract includes a raw/analytical join on attribution keys. |
| History | Exact SQL and requested IDs/labels are retained; export preserves SQL; explicit rerun creates a new linked execution. | History faithfully preserves difficult SQL; it does not translate it into a readable interface. |

Evidence: core views/mappings [1][2]; generators/discovery/guidance [3][4]; history [6]. Existing analytical semantics are valuable: same-source carry respects reset segments, and cross-source carry requires trusted alignment, bounded overlap and an unambiguous earlier observation. Preserve these rules. [1]

Raw desktop generators predate analytical views and signal aliases; the session generator still uses the original ID-based implementation. Correctness and discovery shipped without completing readable query text. [7]

| Promise or plan | Delivery evidence | Remaining scheduling gap |
|---|---|---|
| Diagnostics plan: robot/session-name SQL needs refinement | Its built slice covered catalog/import diagnostics; analytical work was assigned to 3.1–3.2. | No acceptance criteria for readable relation names or metadata predicates were carried into those inspected tickets. |
| Epic 3 / 3.1: direct multi-session SQL, attribution and analytical interpretation | Implemented ID-scoped analytical views and exact discovery. The refined contract explicitly prohibits deriving identifiers from display names. | A published readable SQL interface needs an additive contract, not clients guessing names. |
| 3.2: equivalent field renames and aliases | Implemented robot-scoped signal memberships and canonical/alias columns. | Friendly robot/session naming and default field aliases are separate work. |
| Delivery plan: Epic 3 verification | 3.1–3.7 are recorded built/in review, **not done**; 3.7 still requires person-performed installed acceptance. | Do not treat research or new readability tests as completing that outstanding acceptance. |

This is a bounded absence finding: all seven Epic 3 index entries, plans 3.1/3.2/3.5/3.7, the interpretation contract, epic, delivery implementation plan, diagnostics plan and deferred-work ledger were checked. They contain no actionable ticket closing the named gap. It is not a claim that every ticket in the repository was inspected. [5]

## Recommended interface and naming rules

Publish **`signals.<robot_query_name>`** for analytical queries and **`observations.<robot_query_name>`** for raw inspection. These names are proposals, not existing relations. Each is a native DuckDB view with explicit projections over the existing interpretation or raw layer. Keep the old relations unchanged. The public projection contains readable time/context columns and signal/field names; detailed origins remain available through the existing views and discovery. [1][8]

Use `robot_name` and `session_name` for current display labels, plus `robot_key` and `session_key` for **stable, readable query names**. A key such as `competition_2026` or `practice_1` is not a UUID. Robot keys are library-unique; session keys are unique within a robot. Generate once, persist, and expose them in discovery. Session display labels must agree with the catalog presentation, whose title is not always the stored `sessions.name`. [3]

- **Duplicate names:** label predicates intentionally match every matching label. Never silently choose the first. Discovery lists all matches with season/session context and their readable keys; exact generated SQL uses keys. Suggest meaningful qualifiers first, then allocate a persisted suffix such as `practice_1_2`. Import order must not rename existing keys.
- **Renames:** changing a display label leaves query keys and view names unchanged. A deliberate query-name change retains the old name as an alias; retired names are not reassigned to another identity. Old label predicates naturally stop matching the old label—document that distinction. Stable keys are the normal choice for saved/reusable analyses; opaque IDs remain an optional exact escape hatch.
- **Signals and raw fields:** reuse explicit canonical signal names and aliases. Give unmapped fields stable readable column aliases derived from their original paths, without asserting equivalence. Resolve normalization/reserved-word/case collisions at publication, not through DuckDB's automatic suffixes. Distinct same-path fields stay distinct until an existing mapping explicitly unifies compatible fields. Show the original path, type and source in discovery. [2][8]
- **Incompatibility:** never merge equal-looking names across type, unit or meaning conflicts. Use distinct qualified names and report the conflict; `assert_equivalent` must retain its current inability to override explicit incompatibility. Raw views preserve each observation; they must not coalesce competing fields merely to obtain a prettier name. [2]
- **Multiple robots:** keep each robot's typed relation separate. Compare explicit compatible projections with `UNION ALL`; matching spelling alone is not evidence of shared semantics. Do not publish one universal wide view that silently coerces types.
- **Namespace:** reserve public metadata names, validate against all signal/alias/provenance names, quote identifiers and escape literals centrally. Existing mapped names that collide with new metadata need an explicit published alternative; do not rename the existing analytical column. Double-quoted identifiers remain case-insensitive in DuckDB. [2][8]

This adds a small durable name registry, not a SQL resolver: it maps identities to published view/column names before execution. DuckDB binds the unchanged query to actual views. Start with ordinary view registration per snapshot; retain the existing legacy lazy-preparation path. Because creating wrappers also requires their dependencies to exist, measure preparation cost before adopting eager publication for large catalogs. Do not solve a failed benchmark with a new SQL language or hidden selection rules.

| Alternative | Assessment |
|---|---|
| Named views alone | Fixes FROM; leaves ID predicates and generated columns. Insufficient. |
| Human-readable metadata alone | Removes repeated catalog joins; leaves opaque FROM and field references. Useful but insufficient. |
| **Named views + readable metadata + existing signal aliases** | Smallest complete user-facing change; preserves native SQL and current interpretation. Recommended. |
| User-authored CTEs/catalog joins | Works now, but repeats the plumbing in every analysis. Keep as an advanced option. |
| DuckDB table macros | Native parameterized queries are available, but add another discoverable API and do not settle naming or type conflicts. Defer unless repeated parameterized patterns justify them. [9] |
| Views per session or a global wide table | Session views multiply catalog objects; global columns risk incompatible robot types. Prefer per-robot views and predicates. |
| Materialized readable copies | Introduce data duplication, refresh and invalidation work. Ordinary views need no rewritten telemetry. [8] |

**Bigdata comparison:** its `v_r<id>_fields` already projects short names with `robot`, `event` and `"match"` columns, and its guidance tells agents to discover names and use compatible projections across robots. But its view names still embed IDs, its raw source construction joins active inventory, and its carry uses a different robot/event/match window and COALESCE policy. Borrow the readable projection/discovery idea, not its naming, grouping or carry semantics. [10]

## SQL a person would read and edit

The current templates below come from the shipped generator/contracts. `{robot}`, `{session}`, `{source}` and `{field}` mean discovered identifiers substituted by the caller; they are **not SQL parameters or literal executable syntax**. Proposed examples assume published names `competition_2026`, `practice_1`, `practice_2`, `battery_voltage` and `drive_velocity`. They do **not work in Hawk Scope today**. [1][2][3][4]

**Inspect one signal — current desktop field generator:**

```sql
SELECT _hs_source_time_us, f_{field} AS "Drive velocity"
FROM memory.raw.robot_{robot}
WHERE _hs_source_id = '{source}'
  AND f_{field} IS NOT NULL
ORDER BY _hs_source_sequence
LIMIT 1000;
```

**Proposed raw preview, same non-null-sample intent:**

```sql
SELECT source_time_us, drive_velocity
FROM observations.competition_2026
WHERE session_key = 'practice_1' AND source_key = 'rio_log'
  AND drive_velocity IS NOT NULL
ORDER BY source_sequence
LIMIT 1000;
```

Here `source_key` is a stable readable name within a session, allocated by the same registry. Full observation history omits the non-null filter; analytical signal inspection uses `signals.competition_2026` and `session_time_us` instead. Those are different semantics, not interchangeable formatting. Current guidance already makes the null-history distinction. [4]

**Filter a session — current desktop generator:**

```sql
SELECT *
FROM memory.raw.robot_{robot}
WHERE _hs_session_id = '{session}'
ORDER BY _hs_source_id, _hs_source_sequence
LIMIT 100;
```

**Current supported name filtering**, manually written against today's catalog and raw columns; display strings are illustrative and `sessions.name` is the stored name:

```sql
SELECT t._hs_source_time_us, t.f_{field}
FROM memory.raw.robot_{robot} AS t
JOIN catalog.sessions AS s ON s.id = t._hs_session_id
JOIN catalog.robots AS r ON r.id = t._hs_robot_id
WHERE r.name = 'Competition' AND s.name = 'Practice 1';
```

This catalog join is source-supported by connection/schema definitions in [4], not an executed result.

**Proposed name filtering**, matching all duplicate labels within the named robot view:

```sql
SELECT session_time_us, battery_voltage
FROM signals.competition_2026
WHERE robot_name = 'Competition' AND session_name = 'Practice 1';
```

For exactly one session, including after a display rename, replace the label predicates with `WHERE session_key = 'practice_1'`. The relation already fixes the robot.

**Compare sessions — current supported composition** using an existing mapped signal:

```sql
SELECT _hs_session_id, avg(battery_voltage) AS mean_voltage
FROM memory.analytical.robot_{robot}
WHERE _hs_session_id IN ('{session_a}', '{session_b}')
GROUP BY _hs_session_id;
```

**Proposed:**

```sql
SELECT session_key, avg(battery_voltage) AS mean_voltage
FROM signals.competition_2026
WHERE session_key IN ('practice_1', 'practice_2')
GROUP BY session_key;
```

Both are sample-row averages over the existing analytical timeline, not time-weighted averages. For cross-robot comparison, explicitly union `SELECT robot_key, session_key, battery_voltage` from each compatible robot view, then aggregate; include both keys in grouping.

**Query across field renames — real existing test template** (the signal alias is literally `replacement`):

```sql
SELECT replacement,replacement_origin_field_id,
       replacement_origin_sequence,replacement_origin_time_us
FROM memory.analytical.robot_{robot}
WHERE _hs_source_id='{a}'
ORDER BY _hs_source_sequence
```

It demonstrates that mapped aliases already work; users do not need to join the mapping tables themselves. [2]

**Proposed ordinary analysis after explicitly mapping old/new raw paths to `battery_voltage`:**

```sql
SELECT session_key, session_time_us, battery_voltage
FROM signals.competition_2026
WHERE session_key IN ('practice_1', 'practice_2')
ORDER BY session_key, session_time_us;
```

This projection retains existing reset, ambiguity and alignment behavior. Multiple sources can produce equal or unknown session times; add discovered source/sequence ordering when exact event order matters. Origin inspection remains an advanced query against the unchanged analytical relation, not mandatory boilerplate in every analysis.

## Shared consumers, compatibility and cost

Put the published relation, column, type, display-label/key, scope and time/null semantics in **shared core discovery metadata**. Desktop generators use it to emit fully editable SQL with explicit projections and readable exact predicates; the session action should distinguish raw inspection from analytical samples. CLI schema/catalog output adds those same names and examples while retaining legacy fields. Agent skill examples use the same discovered interface, resolve ambiguous labels before choosing an exact key, and retain existing guidance on nulls, alignment and attribution. Requested context flags remain history metadata, never hidden SQL filters. [3][4][6]

Preserve legacy relation names, field columns, semantics and discovery response fields. Add wrappers rather than changing existing `SELECT *` schemas. Do not rewrite history SQL on read, export or rerun. New generated SQL uses persistent readable keys; old ID SQL continues to bind. Existing mapping edits can already remove aliases from fresh snapshots, so compatibility does **not** mean every old query survives arbitrary deletion or mapping changes. Retained names must never be rebound to a different identity. History reruns still use a new snapshot and do not reproduce historical result rows. [2][6]

Views are not materialized, so the proposal avoids telemetry copies but does not cache results. Expect extra view binding/planning, name-registry maintenance and metadata lookup/join work. Per-robot constants and one-to-one metadata joins keep the design simple; joins must not multiply observation rows. Snapshot-consistent name capture matters during renames and concurrent edits. [8]

Projection/filter pushdown exists in DuckDB's Parquet reader, but that does not establish pushdown through Hawk Scope's analytical expressions or DuckLake. Session predicates added outside an analytical view may still leave substantial interpretation work. Measure `EXPLAIN ANALYZE`, preparation time, scan volume and peak memory against equivalent existing queries. No performance claim or numeric improvement is established by this research. [1][11]

## Bounded implementation sequence and acceptance

Create **three dependent stories**, with one shared contract decision before code. This is proposed work, not an approved implementation or a claim that tickets now exist.

1. **Publish names and raw query interface.** Extend catalog metadata/migrations and shared discovery; persist robot/session/source keys and raw field aliases; implement `observations.*` projections in `src/core/query.rs`. Contract settles collisions, label-versus-key semantics, rename aliases, deleted-name reservation and metadata namespace. Acceptance: duplicate/case/quote/reserved-name fixtures; exact selection after rename; no silent retargeting; same raw row counts, types and nulls as legacy SQL; old `SELECT *` shape unchanged.
2. **Publish analytical signal views.** Reuse `src/core/mappings.rs` and analytical bindings; add `signals.*` without changing carry rules. Acceptance: old/new compatible field paths use one signal column; incompatible type/unit/meaning remains separate/rejected; two robots never merge by spelling; reset, ambiguous-origin, equal-time and unsupported-decoder fixtures retain existing results. Compare preparation/query plans and memory for one session, several sessions, wide schemas and many robots before selecting a registration strategy.
3. **Use the interface everywhere.** Update `src/desktop/model.rs`, catalog actions/query UI as needed, CLI schema/discovery, `skills/hawk-scope` guidance and packaged resources. Acceptance: the four tasks above are generated/copied/executed through desktop and CLI with the same published names; history export remains byte-for-byte SQL and reruns create linked records; concurrent mapping/name edits respect held snapshots.

**Readability is acceptance, not an aspiration:** snapshot-test the actual generated SQL for all four tasks. Ordinary examples must contain meaningful FROM/column names and readable exact predicates, with **no** UUID literal, `robot_<hex>`, `f_<id>`, `_hs_` field, catalog join or `SELECT *`. Inspect the rendered editor/copy output as well as string assertions. An unfamiliar reviewer must identify robot, sessions, signal and raw-versus-carried semantics from SQL plus published discovery without translating IDs. Advanced provenance queries are exempt. Correctness tests compare values, row multiplicity, types, nulls and selection to the legacy interface; pretty text alone does not pass.

Reuse the existing mapping/alignment/interpretation, CLI, desktop and agent-package fixtures. During implementation run affected tests first, then required broader checks after fixes settle, with one Cargo coordinator; record exact command, source state, executed count and output. This research ran no Cargo or application tests and claims no passing test evidence. [12]

**BMad handoff:** give this report to **`bmad-agent-po` (Sofia)** for REPLAN: adopt the readable-query requirement, add the three dependent entries with acceptance criteria, update the delivery plan and the diagnostics gap, and preserve the pending 3.7 human acceptance. Because core, desktop and agents share the naming contract, use a narrow **`bmad-architecture`** update if Sofia cannot settle it directly; then return to Sofia to adopt that companion and refine/schedule entries. `bmad-build` follows only for a ready story. This is the installed Method's route for changed inputs and cross-component decisions, not a restart of product planning. [13]

## Evidence and remaining uncertainty

Citation anchors and all local report links were checked; independent semantic verification and BMad structure/prose review are recorded in [verification evidence](digests/verification.md). The seven tracked load-bearing code/history claims were verified; proposals are recommendations, not verified implementation.

Recheck code citations after changes to query/mapping/discovery/history, and planning status before scheduling. Open implementation questions are the final published names, acceptable catalog-size/preparation budget, and migration details for reserved readable aliases. They do not require a new SQL language. No ADR is proposed from history: the research found implementation choices, but insufficient decision rationale to manufacture a historical tradeoff record.

Independent code researchers did not receive planning intent. The planning researcher had an explicit document grant; the parent handled the comparison and synthesis without that firewall.

Sources below were accessed **2026-11-16**. Repository sources are Hawk Scope maintainers at **fe88d30**, except bigdata at **3ce7965**. Planning records establish intent/status only. DuckDB Foundation documents are undated. Digests retain the fuller evidence and search limits.

| Ref | Source and precise anchor |
|---|---|
| [1] | [Core digest](digests/core.md); src/core/query.rs:198-237 (RawRelations) @ fe88d30; src/core/query.rs:340-395 (prepare_raw_views) @ fe88d30; src/core/query.rs:400-497 (prepare_analytical_view) @ fe88d30. |
| [2] | [Mappings evidence](digests/core.md); src/core/mappings.rs:77-219 (validate_input) @ fe88d30; src/core/mappings.rs:279-328 (save_signal) @ fe88d30; src/core/mappings.rs:401-403 (names_selection) @ fe88d30; tests/mappings.rs:7-150 (aliases_follow_latest_binding_reset_and_pinned_mapping) @ fe88d30. |
| [3] | [Surface digest](digests/surfaces.md); src/desktop/model.rs:380-398 (field_sql) @ fe88d30; src/desktop/model.rs:32-46 (title) @ fe88d30; src/desktop/model.rs:282-314 (robot_label) @ fe88d30. |
| [4] | [CLI/agent evidence](digests/surfaces.md); src/core/storage.rs:620-725 (discover) @ fe88d30; [catalog connection and table definitions](../../../src/core/storage.rs), lines 202 and 338–339; [CLI dispatch](../../../src/cli.rs), lines 742–748; [Agent skill](../../../skills/hawk-scope/SKILL.md), lines 29–52; [query contract](../../../skills/hawk-scope/query-contract.md), lines 15–74 and 107–118. |
| [5] | [Planning digest](digests/history-plans.md); [diagnostics plan](../plan-catalog-import-diagnostics.md), lines 22,80,106–110; [Epic 3](../tickets/epic-trusted-analysis/epic-trusted-analysis.md), lines 25–35; [interpretation contract](../tickets/epic-trusted-analysis/interpretation-contract.md), lines 7–11,39–40; [ticket index](../tickets/epic-trusted-analysis/tickets/tickets.toml), all seven entries; [3.1 plan](../tickets/epic-trusted-analysis/tickets/story-query-two-sessions-through-one-interpretation-contract-plan.md), line 69; [delivery implementation plan](../delivery-plan/implementation-plan.md), lines 5,58–64,95; [3.7 plan](../tickets/epic-trusted-analysis/tickets/story-verify-and-deliver-interpreted-comparisons-plan.md), lines 20–22,132,149; [deferred ledger](../deferred-work.md), lines 1–3. |
| [6] | [History evidence](digests/surfaces.md); src/core/history.rs:18-69 (Submission) @ fe88d30; src/core/history.rs:234-264 (capture_context) @ fe88d30; [submit/query lifecycle](../../../src/core/history.rs), lines 707–745,842–943; [CLI history export/rerun](../../../src/cli.rs), lines 819–868. |
| [7] | [History digest](digests/history-plans.md); 4d96f6a "Implement telemetry catalog and simplify egui desktop"; e7632e1 "feat: query two sessions through one interpretation contract"; 86bcc23 "Add robot-scoped equivalent field mappings and query aliases"; baf2360 "Add durable query history and safe desktop and CLI reuse". |
| [8] | DuckDB Foundation: [CREATE VIEW](https://duckdb.org/docs/2.0/sql/statements/create_view), [identifiers](https://duckdb.org/docs/2.0/sql/dialect/keywords_and_identifiers). |
| [9] | DuckDB Foundation: [CREATE MACRO](https://duckdb.org/docs/2.0/sql/statements/create_macro). |
| [10] | [Comparison digest](digests/comparison-and-duckdb.md); bigdata [query.rs](../../../../bigdata/src/query.rs), lines 303–379,579–606,655–660; [lake.rs](../../../../bigdata/src/lake.rs), lines 756–800; [agent knowledge](../../../../bigdata/src/prompts/analysis_knowledge.md), lines 3–25. |
| [11] | DuckDB Foundation: [Parquet partial reading](https://duckdb.org/docs/2.0/data/parquet/overview#partial-reading). |
| [12] | [Inspected test inventory](digests/core.md), [surface test inventory](digests/surfaces.md); no execution evidence asserted. |
| [13] | Installed BMad [Method help](../../../.agents/skills/bmod-method/help/help.md), Routing and skill descriptions, retrieved with `knowledge.py --content`; [initiative](../initiative-telemetry-catalog.md). |

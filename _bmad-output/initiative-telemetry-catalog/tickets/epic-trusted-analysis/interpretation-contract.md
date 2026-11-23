# Shared interpretation contract

Story 3.1 contract, 2026-11-13, amended by story 3.17 on 2026-11-22: filled values now come from one row per source timestamp, each signal keeps only its origin time, and cross-source carry is a documented query.

Story 3.1 contract, 2026-11-13. The user approved sample-driven rows, preserved source order for equal times, bounded carry-forward and observation-time provenance without an invented expiry threshold. Sessions remain separate timelines. This extends parent AD-2/AD-4/AD-5/AD-6 and local LC-1/LC-2/LC-4; it consumes the implemented contract in `docs/catalog-handoff.md`.

## Query shape and selection

Keep discovered raw relations unchanged. Add discoverable robot-scoped analytical relations with typed field columns and queryable robot, session, recording, source, source-sequence and continuity-segment attribution. Discovery supplies exact relation/column identifiers and field types to both adapters; clients do not construct identifiers from display names. Keep distinct source field bindings until an explicit equivalent mapping exists in 3.2. Comparing two compatible source bindings in 3.1 uses explicit SQL projection/UNION/JOIN, not name-based identity inference.

Publish `epochs.<robot>`, one row per session, source and source timestamp, and `signals.<robot>` over it, which fills each signal forward and adds `<name>_origin_time_us`. Both are ordinary views. DuckDB computes only the columns a query names. Do not force nested result encodings unsupported by the existing query result contract.

SQL relations, predicates and joins select data. No extra source-selection setting, hidden desktop scope or automatic source precedence is introduced. Do not append identity columns to arbitrary user projections or aggregates; attribution is available in relations and retained in comparison examples. Unknown identifiers fail explicitly rather than substituting a signal. SQL without ORDER BY has no output-order guarantee.

## Samples, ordering and continuity

Produce one filled row per source timestamp of a source. Values reflect that timestamp and earlier observations of the same source only. Among values logged at one timestamp, the last by source sequence wins; `observations` keeps every value. A timestamp where no requested signal changed still has a row. No mandatory uniform resampling or periodic synthetic rows. Users may explicitly aggregate or sample in SQL, and averages over filled rows are per epoch.

Carry-forward partitions include robot, session, recording and source. Each supported source file has one continuous clock: neither WPILog nor Hoot restarts its clock inside a file, and values stored out of time order (Hoot frames arrive late, by seconds on a CANivore) are ordered by source time. A single known source/reference clock supports local interpretation; grouping files into a recording alone never proves shared clocks. Other sources remain separate until 3.3 establishes cross-recording evidence. Amended 2026-11-22 (story 3.17): the 3.1 rule that a backwards timestamp in file order starts a new continuity segment is withdrawn; real logs showed it splits Hoot logs into thousands of pieces and never marks a real restart.

Preserve source timestamps. A reference source uses offset zero relative to itself, not subtraction of its file start. Expose session time only where its reference relation is established; other sources retain unknown shared-session placement until evidence places them. Unknown offset, method or measured uncertainty stays unknown, never a guessed zero confidence interval. Equal-time ordering across different sources does not prove causality or continuity. Story 3.3 defines evidence-based cross-recording merging without weakening these boundaries. Amended 2026-11-22 (story 3.17): automatic placement is measured, not exact. Clock anchors use each source's smallest wall-clock delay, and enable transitions match within 100 ms at a unique offset; each placement records its measured residual and an uncertainty equal to it (a few milliseconds for anchors, about 20–35 ms for transitions on real matches). That uncertainty is the evidence's spread, not a bound on a delay both sources share.

## Value origin and staleness

Every filled value has `<name>_origin_time_us`, the source time of the observation that supplied it, on the row's own source. A repeated identical value moves it forward. The contributing field and sequence come from the documented provenance query on `observations`; the contributing source is the row's own. Distinguish an observation at this row from a carried value by comparing the origin time with the row's time. Before the first value in a source, the field and its origin are absent. Sparse missing samples do not erase the last value; nested payload nulls remain payload data. Preserve exact integers, arrays and opaque values under the existing result encodings.

Expose observation time so SQL can compute age in microseconds within the same established clock domain. If an age is exposed directly, it must agree with that calculation; unknown/noncomparable clocks yield unknown age. Do not turn age into a default expiration or measured quality assertion. Users can apply explicit age predicates in SQL. Apply time-range filtering to the resulting analytical rows: the first returned row may depend on an earlier observation outside the filter. Optimization must retain those predecessors within the same continuity partition.

Keep result run/snapshot identities. A query builds and reads its analytical schema and interpretation from the same starting snapshot as telemetry. Later imports cannot add rows or fields to it; subsequent explicit runs see committed changes. Desktop retains the existing changed-catalog notice and Previous result behavior. Value age, unknown alignment and a result from an older catalog snapshot are different facts. Story 3.5 extends this acceptance to mapping/alignment mutations once those operations exist.

## Integration and recovery

Both adapters invoke the shared query service; the current Catalog/SQL layout and exact-value inspector remain the presentation. Discoverable raw/analytical identifiers belong in field details; alignment warnings belong beside the affected recording/session. No mapping editor, chart workspace or alignment correction editor is needed in 3.1.

Preserve the existing read-only boundary, limits, cancellation, truncation and error envelopes. Any new durable continuity/interpretation records use the same DuckLake transaction boundary and must round-trip through regeneration and backup/restore with stable associations. Query-local derived views need no independent durable cache. Record schema/archive compatibility changes before introducing new persisted objects; never silently reinterpret existing libraries or bypass normal application writes.

## Implementation guidance for subsequent stories

The 2026-11-13 follow-up emphasizes reuse of SQL and DuckLake mechanics. This guidance does not pull later features into 3.1.

- **3.2:** Support several queryable names for one canonical signal, including old and new names across recordings. Prefer direct source-field-to-signal and alias-to-signal associations, exposed through generated SQL views. Let DuckDB bind names and execute queries; avoid a custom SQL resolver, alias chains or fuzzy equivalence inference. A native column rename alone does not provide simultaneous aliases. Discovery should identify the canonical signal and its available names; verify that ten valid aliases resolve to the same values and provenance without copying stored telemetry. Reject ambiguous names under the engine's identifier rules. Direct links prevent cycles by construction.
- **3.2 compatibility:** Retain robot isolation, declared-type checks, known unit/meaning incompatibility rejection and stale-edit protection. Require an explicit equivalence assertion when meaning or units cannot be established from available metadata; absence of metadata is not proof of compatibility. Do not invent a unit taxonomy or semantic-inference subsystem. Distinguish adding a name from declaring that separately recorded fields represent the same signal.
- **3.3–3.4:** Store offsets and alignment evidence as interpretation metadata. Compute session time from raw source time plus the applicable offset in the query view; corrections do not rewrite raw timestamps or duplicate telemetry. Preserve segment boundaries and unknown alignment. Numerical confidence and continuity evidence remain 3.3's gate.
- **3.5:** Extend the existing query transaction to read mappings and alignment from the same DuckLake snapshot as telemetry. Reuse current reader lifetime, cancellation, run identity and changed-input notices. Focus on integration checks and fixes for reads/caches that escape that transaction; no separate snapshot engine, dataset copying, historical-result store or user-facing version management is required.

## Bounded verification fixtures

The builder creates executable fixtures and an independent expected-row manifest from this specification before implementing views. These are constructed semantic fixtures, not claims of real-capture alignment accuracy. Use the existing small WPILog writer and normal import path into a disposable library. Each source below belongs to its own practice session on robot A. Declare integer fields x/y; sequence below describes data-observation order.

Story 3.17 replaces the expected rows below with seven epochs, shown in story 3.17's criterion 2 and `tests/fixtures/interpretation-expected.json`: both values at A time 10 form one row where x is 42, and each filled value reports its origin time instead of its sequence. The observed values are unchanged.

| Source / session | Sequence | Source time (us) | Observed | Expected analytical x, y | Origin sequence x, y |
| --- | --- | --- | --- | --- | --- |
| A / S1 | 0 | 10 | x=9007199254740993 | 9007199254740993, absent | 0, absent |
| A / S1 | 1 | 10 | x=42 | 42, absent | 1, absent |
| A / S1 | 2 | 15 | y=7 | 42, 7 | 1, 2 |
| A / S1 | 3 | 20 | y=8 | 42, 8 | 1, 3 |
| A / S1 | 4 | 2 | y=9 (clock regression) | absent, 9 | absent, 4 |
| A / S1 | 5 | 3 | x=5 | 5, 9 | 5, 4 |
| B / S2 | 0 | 10 | y=11 | absent, 11 | absent, 0 |
| B / S2 | 1 | 12 | x=6 | 6, 11 | 1, 0 |

Name the fixtures `interpretation-session-a.wpilog` and `interpretation-session-b.wpilog`. Assert eight raw observations and seven epochs; exact integer strings survive both adapters. At A time 15/20, x has age 5/10 us and origin time 10. A filter selecting time 20 still returns x=42. The late A events at 2/3 us sort first by time; S2 starts without S1's x.

Add `interpretation-other-robot.wpilog` with a same-named incompatible field to prove isolation and no implicit type coercion. Add a distinct source attached to S1 with unknown alignment to prove no cross-source carry-forward or invented session offset. Cross-source values come only from the documented query in `skills/hawk-scope/query-contract.md`, which takes the latest strictly earlier value inside the aligned overlap and gives null for unknown alignment or different values from several sources at the same time; equal values at one time give that value. Include a repeated identical update and missing-field case in a separate tiny variant; preserve their exact raw multiplicity. Assert invalid/mutating SQL, zero rows, cancellation and explicit truncation via existing focused harnesses.

Reuse the public `tests/fixtures/synthetic-two-double.hoot` through normal import as a bounded Hoot raw/unknown-alignment check. Real recording evidence is the accepted 2.11 small Q48 Hoot oracle; it does not prove alignment. No large private-log scan or repetition of the unpassed private Q48 WPILog timing check is required for 3.1.

Run Windows CLI/core tests and desktop adapter tests sequentially; each tiny fixture import/query command gets a 30-second deadline, preserving existing runtime defaults. Record actual commands, expected rows and durations. A native Windows smoke checks discoverability, the two-session SQL result and exact-value inspection; agent-operated evidence must be identified as such. Human installed acceptance remains explicit in 3.7. Linux/macOS runtime evidence remains release preparation.

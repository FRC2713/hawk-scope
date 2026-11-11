# Schema simplification review

Reviewed 2026-11-11 against accepted LC-1–LC-10, the local epic, the unadopted storage/query proposals, and selected `../bigdata` implementation and experiments. This review recommends implementation simplifications, not changes to accepted behavior. Source documents may subsequently incorporate these recommendations. No builds, ingestion or data mutations were performed.

## Recommendation

Keep stable domain identities and the small source/field registries. Remove per-observation publication generations, avoid unconditional field-presence lists, and replace a universal change-event graph with current metadata revisions and deletion tracking. Most provenance is useful once per source; it need not be repeated physically on every sample.

Minimum physical raw observation:

```text
source_id
source_sequence: BIGINT
source_time_us: BIGINT
typed field values
[clock_segment: source-local ordinal, only when decoder evidence requires it]
```

Robot/session/recording IDs can remain convenient columns in the public raw view, joined from the source registry in the same snapshot. A SQL view column is not necessarily duplicated stored data. Preserve repeated and equal-time observations; the sequence is decoder order within one source, not a cross-recording ordering claim.

## Keep, derive, defer or remove

| Item | Recommendation and consequence |
| --- | --- |
| Stable robot/session/recording/source IDs | **Keep.** These represent different domain objects and relationships. Names, paths and engine snapshot numbers are unsuitable portable identities. Stable IDs survive regeneration and later synchronization. Collapsing these entities would confuse a recording with its constituent files or a session with independent clocks. |
| `generation_id` on every raw row and `_hs_generation_id` in raw SQL | **Remove from the minimum contract.** Atomic replacement of all current rows for a source plus DuckLake snapshots already separates readers' old and new versions. Retain an expected source revision and, where retry reconciliation needs it, the last committed operation token on the source. Do not remove stale-update detection. A distinct generation token is justified only if implementation introduces simultaneous generations that need explicit selection. |
| Generic change ID + entity ID + prior/new revision + operation ID for every mutation | **Defer the universal event log.** Keep entity revision, a library-local modified sequence and retained deletion markers when deletion is offered. Write these atomically with entity changes. This meets internal change detection and stale-edit rejection without defining remote replay/conflict semantics. Local sequence/revision is not a cross-library ordering or merge algorithm. |
| UUIDs for all revisions, changes and generations | **Simplify.** Portable entity IDs remain UUIDs; integer revisions and local change sequence suffice for local comparisons. Use operation identities where uncertain-commit reconciliation needs them. A generic UUID graph has no demonstrated first-release reader. |
| `_hs_observed_fields` list of field IDs on every row | **Defer unconditional adoption.** Require a decoder fixture demonstrating a top-level explicit-null sample distinct from “no update” before adding presence encoding. WPILib's documented annotation logging cannot log null. This is not proof about all Hoot/REV inputs. If a supported decoder needs this distinction, preserve it with a tested encoding; do not silently discard it. Nested JSON null and an absent telemetry observation are different issues. |
| Source ID, exact time and source sequence per observation | **Keep.** These support attribution, precise ordering and preservation of equal-time repeated samples. Neither timestamps alone nor aggregated analytical rows can reconstruct the original observation stream. |
| Robot/session/recording IDs, source format/version and original paths per observation | **Derive from source metadata where invariant.** Keep source-level values once and expose useful IDs through one-to-one joins in the same snapshot. Store clock/reset metadata at the narrowest level where it actually varies; avoid manufacturing a globally identified segment for every file. |
| Field registry and source-entry bindings | **Keep, but bound its purpose.** Robot-scoped meaning/type/unit and source bindings are application semantics. Native DuckLake field IDs solve physical column evolution, not semantic equivalence. Avoid a second catalog of physical schema history already maintained by DuckLake. Do not merge fields solely because names/types match. |
| Separate native field type and semantic-field cached type | **Derive or validate, rather than silently duplicate.** `bigdata` has explicit repair/fallback code for stale cached identity types. A declared semantic type may be legitimate, but it must have a distinct purpose and compatibility rule; a redundant copy should have one authority. |
| Full source digest, byte length, decoder version and retained-original reference | **Keep once per source.** They justify exact-byte duplicate handling, provenance and regeneration. Preserve the full digest as authoritative, rather than adopting `bigdata`'s shortened source label as identity. |

The local epic explicitly requires stable identity and change tracking; deleting these outright would violate scope. Conversely, it does not require a replayable synchronization journal, generation UUID on every sample, or an observation-presence list. Those are proposed representations.

## Evidence and limits

- [Local epic](../../epic-local-catalog.md), requirements R11 and constraints, requires regeneration preserving stable identities and tracking suitable for later sync. [Accepted architecture](../architecture-local-catalog.md), LC-4/5/8/10, requires atomic publication, durable reconciliation, backups and robot-scoped exact-content duplicate handling. Simplification must preserve those outcomes.
- [DuckLake snapshots](https://ducklake.select/docs/stable/duckdb/usage/snapshots) provide committed schema/data versions and transaction snapshots. Removing row-level generations is an inference from that mechanism **combined with** the draft's atomic source replacement; it is not a claim that snapshots replace application identities.
- [DuckLake data change feed](https://ducklake.select/docs/stable/duckdb/advanced_features/data_change_feed) describes changes between snapshots and limits after compaction/expiration. Do not substitute this retention-dependent feed for durable application change/deletion tracking required by future synchronization.
- [DuckLake schema evolution](https://ducklake.select/docs/stable/duckdb/usage/schema_evolution) explains native field IDs across catalog and Parquet schema versions. Reuse that physical machinery while retaining application meaning and robot scope.
- [WPILib annotation telemetry limitations](https://docs.wpilib.org/en/stable/docs/software/telemetry/robot-telemetry-with-annotations.html#caveats-and-limitations) state that null values cannot be represented in log data. This supports deferring a universal presence-list cost for the WPILib tracer, not an all-format assertion. [WPILib data logging](https://docs.wpilib.org/en/latest/docs/software/telemetry/datalog.html) documents typed entries and append records.
- [`bigdata` field tables](C:/Users/wtoth/Src/bigdata/src/db.rs:83) and [semantic identities](C:/Users/wtoth/Src/bigdata/src/db.rs:113) distinguish discovered robot-scoped fields from aliases. [Type repair](C:/Users/wtoth/Src/bigdata/src/db.rs:1204) demonstrates the maintenance cost of duplicating discovered type into identity metadata. These are implementation evidence, not instructions to copy the old schema.
- [`bigdata` source hash](C:/Users/wtoth/Src/bigdata/src/ingestion.rs:467) computes full SHA-256 and a shortened label; [null extraction](C:/Users/wtoth/Src/bigdata/src/ingestion.rs:341) skips null cells. That skip is evidence of existing assumptions, not proof that all source formats lack explicit null observations.
- [`bigdata` equal-time test](C:/Users/wtoth/Src/bigdata/src/query.rs:1563) demonstrates analytical collapse of equal-time narrow rows. This is why the new raw contract must retain sequence and original observations even if an analytical view later combines them.
- [Experimental handoff corpus](C:/Users/wtoth/Src/bigdata/docs/parquet-ducklake-agent-handoff.txt:163) reports 899 files and 42,593,328 rows across three robots. [WAL and publication findings](C:/Users/wtoth/Src/bigdata/docs/parquet-ducklake-agent-handoff.txt:259) support held-reader snapshots and atomic source-marker reconciliation. They do not establish a production migration mandate or require the proposed generic operation ledger.

## Fix now versus refinement

Fix the draft now: remove unconditional per-row generation and presence-list requirements; replace universal change records with minimal revision/deletion tracking; make derived provenance explicit; preserve required stable identities and commit reconciliation.

Leave to implementation refinement: exact UUID physical encoding, column names, whether a proven decoder needs compact presence information, source-local clock segmentation, and performance of generated views. Prove explicit-null and reset cases with real fixtures before committing to extra per-row metadata. No storage-saving percentage is claimed: repeated columns may compress, and measurement on the chosen physical layout is still necessary.

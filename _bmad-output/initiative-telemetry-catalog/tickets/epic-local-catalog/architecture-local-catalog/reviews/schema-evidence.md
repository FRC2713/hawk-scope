# Storage schema evidence for the opening tracer

2026-11-10. Read-only source/evidence review; proposal, not architecture adoption. No build, benchmark or live-data access was performed.

## Recommended starting shape

Use one sparse, typed raw table per robot within the selected shared DuckLake catalog. Store stable internal field identifiers as physical column names and expose original names/type/unit through a robot-scoped registry and query bindings. This keeps same-named incompatible fields distinct without forcing a catalog-wide type union. Do not physically rewrite old raw values when a user establishes a rename mapping; the later interpretation layer owns equivalence.

Suggested raw-row seed: imported source identity, recording identity, session identity, exact source time in microseconds, stable source decode sequence, and sparse typed field columns. A robot identity may be explicit as an integrity-check column despite the table's robot ownership. Preserve source clock/reset information; a continuity marker is evidence, not inferred synchronization. Keep aligned session time derived from interpretation metadata. Preserve all raw observations: equal timestamps are not duplicate samples. If a decoder expands one source record into multiple rows, define a stable subrow ordinal rather than relying on physical row/file order. A stable raw sample key can then use source identity plus decode/subrow ordinal; regenerated physical files have new generations but preserve semantic identities.

| Application record | Minimum responsibility |
| --- | --- |
| Robot | Stable identity, season, display name, optional team metadata; display names are not storage keys. |
| Session | Stable identity, robot, match/practice metadata and mutable practice labels. |
| Recording | Stable individual recording/run identity, session membership and source-clock provenance; Hoot run grouping does not erase individual file identities. |
| Imported source | Robot-scoped import identity and content identity, retained-original location, original filename/folder provenance, decoder/layout version, committed publication/generation. |
| Content identity | Full original-byte digest and byte length. Keep distinct from robot-scoped assignment; physical byte sharing is not required by this proposal. |
| Field registry | Stable robot-scoped raw field identity, original namespace/name, declared type/unit when available, physical column identity. |
| Source field binding | Source-native channel/entry identity and generation mapped to the raw field identity; names alone cannot resolve repeated channel names with incompatible declarations. |
| Publication | Durable operation identity and source/generation membership committed with telemetry, supporting uncertain-commit reconciliation. |

Mappings, alignment and publication belong in the same transaction domain already selected by LC-4. Tables for later knowledge/history/saved-analysis entities remain with their owning epics; this is not a request to implement them in the tracer. Exact foreign-key/uniqueness enforcement is a shared-core responsibility to validate against the chosen backend's capabilities, not assumed from SQL table declarations.

## Evidence and boundaries

- `../bigdata/docs/parquet-ducklake-agent-handoff.txt:163` records 899 files, 42.6 million rows, three robots and 3,919 union columns. Per-robot widths were 3,195, 423 and 774. Its layout experiment and topology tests support one shared catalog with per-robot tables; they do not establish universal performance superiority or production packaging readiness.
- `../bigdata/bench/experiments/storage_layout_followup.py:109` creates separate robot tables and registers their files; the exact exported application SQL is replayed. Lines 136 onward explicitly pad missing selected-file columns to the robot schema because pruning otherwise removed `source_sequence`. Hawk Scope must bind each query to a consistent robot schema snapshot, including fields absent in a particular source.
- `../bigdata/src/query.rs:288` orders analytical rows using aligned time, origin, source, raw time and source sequence; its `analytical_view_collapses_equal_timestamp_narrow_parts` test at line 1563 preserves two narrow raw parts at the same timestamp and only collapses the analytical result after filling. The raw importer must not collapse equal-time rows. The old analytical partition does not supply Hawk Scope's new reset/continuity guarantees and should not be copied unchanged.
- `../bigdata/src/ingestion.rs:467` hashes file bytes with SHA-256 but returns a 16-hex prefix as its directory/source identifier. The full digest is retained. Use full content identity for authoritative duplicate checks; a short display/path label must not define semantic uniqueness.
- `../bigdata/src/db.rs:83` defines discovered fields unique by robot and raw name; line 124 gives raw-name membership the same uniqueness. That source model is evidence only and is insufficient for the accepted requirement that changes in type/unit/meaning create distinct fields. Likewise its local autoincrement IDs should not become the sole cloud-exchange identity by accident.
- `../bigdata/src/ingestion.rs:1897` prefixes Hoot channels with a sanitized source label and rejects reserved system names. Hawk Scope should keep source-native names in metadata and use collision-free internal IDs for physical columns rather than depending on sanitized names for uniqueness.
- The handoff's schema-evolution experiment at lines 273-281 records successful additions/rename and rejected incompatible VARCHAR conversion, physical normalization needed after INTEGER-to-DOUBLE evolution, and precision loss for BIGINT `9007199254740993` converted to DOUBLE. Keep clocks, ordering and identifiers exact. A permissive union or widening must not quietly change a logical field's type or stored value.
- The same report records 53 files needing typed normalization of NULL array elements. A field's type must come from its declared schema/registry, not from an all-null batch's observed values. If supported source values can represent an explicit null distinct from no update, the decoder-to-storage contract must retain that distinction; ordinary sparse SQL NULL alone cannot encode both. Do not add machinery for source types that do not have this distinction.

## Tradeoffs still owned by refinement

Per-robot wide sparse tables align with the measured reference and avoid making every raw query pivot a generic value store. They still require a field registry, may accumulate thousands of columns, and need explicit typed-array/nested-value handling. A tall value representation is possible but was not the measured adoption path; it would need a separate justification and tests for typed access and pivot cost.

Do not copy experimental partitioning by robot/event/match/origin/source as an adopted layout. It served a registration comparison; high-cardinality source partitioning is not demonstrated optimal. Keep initial partitioning, compaction and target-file sizing as bounded implementation choices tied to actual fixtures.

Semantic equivalence cannot always be inferred from a raw name and type. Source declarations and later explicit mapping decisions must govern it; a schema contract should not promise automatic detection of unannounced meaning changes. Cross-source deterministic tie order also does not prove temporal alignment. These limits preserve the accepted product behavior without new user-facing selection or live-recording workflows.

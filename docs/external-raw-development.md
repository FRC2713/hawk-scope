# Direct raw and analytical SQL development contract

This is a development-only interface for disposable new libraries. External support
remains gated on Stories 3.15 and 3.16 (reader-safe maintenance, upgrades and archives).
Do not use this recipe with a user's existing library, run destructive maintenance,
or replace a directory while external readers are attached. Raw and analytical definitions are published together by the writer.

New libraries use metadata schema **11**, typed-payload layout **1**, public contract **2** and generator **2**. Prior writers accepting at most metadata 10 reject the target. Existing metadata 5-8 and 10 are accepted by the explicit `upgrade` command; metadata 9 and unknown versions are rejected. Queries and discovery never upgrade or repair definitions implicitly. Schema 10 remains readable with contract/generator 2/2; upgrade publishes the metadata-11 barrier without changing interpretation.

```text
hawk-scope --library PATH upgrade
hawk-scope --library PATH repair
```

Upgrade prepares legacy names only when absent, preserving existing keys, aliases, reservations, mappings and alignment. Repair requires recorded ownership and supported versions. Missing or corrupt owned robot/discovery definitions are rebuilt atomically; occupied names without ownership produce `publication_conflict`. Move an unowned conflicting object before retrying. Unsupported metadata, payload or SQL versions require a compatible application. Missing ownership requires a verified backup, not inferred ownership.

Both commands serialize writers, retain historical snapshots/files and validate the generated graph in a fresh connection before reporting success. Interrupted precommit work rolls back; uncertain commit is reconciled against metadata version, publication sequence, generated definitions and stored fingerprints. Retry is idempotent. These additive operations do not establish external-reader quiescence; the Story 3.15 reset and destructive-maintenance refusals remain in force.

Archive format **5** includes `public_versions` in payload-layout/SQL-contract/generator order, currently `[1,2,2]`. It supports metadata 5-8, 10 and 11. Format **4** remains supported only for metadata 5-8. Restore checks source-version-specific authoritative tables, hashes, paths and runtime, regenerates all durable definitions in private staging, validates with a fresh connection, then publishes to a new destination without replacement. Archived publication fingerprints are not trusted as definition evidence. Originals retained in the archive support regeneration after the source library and external logs are gone. Failure before destination publication leaves no usable partial destination. Runtime mismatch or invalid archives require a compatible archive/runtime, not bypassing validation.

## Compatible offline client

The Windows development probe uses ordinary Python `duckdb==2.0.0`, native commit
`d54cbbe3df`, and the preinstalled extensions from `runtime/windows_amd64`.
It imports no Hawk Scope code. Runtime hashes and SQLite source ID are emitted by
`python scripts/probe_external_raw.py`; the accepted hashes are:

| Input | SHA-256 |
|---|---|
| `_duckdb.pyd` | `d76f91a658596313787fc4e6cdfb8b6d1889f9ecc695f3e6d456db1b98f6ff15` |
| DuckLake extension | `7911b129dc10b725c7d8ba59b840f5dadf64622f751ebed250aa9d28242b1bbf` |
| SQLite extension | `21767701412cf4be828ddc8c2ae6c07f122024b4c31616d8ee79c19852748be9` |

SQLite is 3.54.1, source ID
`2026-10-16 14:45:20 555e07ef33f69a0957d24d8e555b702464a131d6f1607f4c3c1e4551e8e6ca76`.
The catalog must already use WAL (normal Hawk Scope initialization does this).
The initial native probe without WAL failed writer commit with `database is locked`;
the WAL probe passes. The PATH DuckDB 1.4.0 shell is incompatible. Install matching
client/extension files before disconnecting; do not use `INSTALL` during analysis.
No physical network-isolation test is claimed: automatic installation/loading is
disabled and all extensions are loaded from existing explicit paths.

## Read-only attachment

First verify in the host filesystem that `/existing/library/catalog.sqlite` is a
regular existing file, and `/existing/library/data` is the intended existing data
root. Refuse a missing path. Open the client with `allow_unsigned_extensions=true`
for the locally built SQLite extension, then run:

```sql
SET autoinstall_known_extensions=false;
SET autoload_known_extensions=false;
LOAD '/preinstalled/sqlite_scanner.duckdb_extension';
LOAD '/preinstalled/ducklake.duckdb_extension';
ATTACH 'ducklake:sqlite:/existing/library/catalog.sqlite' AS analysis
    (DATA_PATH '/existing/library/data', AUTOMATIC_MIGRATION false, READ_ONLY);
BEGIN;
SELECT schema_version FROM analysis.catalog.library; -- require exactly one row: 10 or 11
SELECT * FROM analysis.discovery.contract;           -- require contract/generator 2
SELECT * FROM analysis.discovery.columns;
SELECT * FROM analysis.observations.robot_key;
COMMIT;
```

Use the actual immutable robot key or retained alias from `discovery.identities`.
Quote relation and column identifiers as SQL identifiers; aliases may contain spaces
or punctuation. Explicit catalog qualification works without `USE`; alternatively
`USE analysis` followed by `observations.robot_key` works. Do not capture application
`memory` objects or register any views in a reader.

Use a caller alias that does not collide with any referenced schema: avoid `raw`,
`telemetry`, `catalog`, `analytical`, `signals`, `observations` and `discovery`. Native DuckDB ambiguously binds
two-part stored references when a catalog and schema share a name. Both
`first_reader` and `second_reader` are tested in fresh processes. This is an explicit
runtime alias restriction, not a requirement to use `lake`.

`BEGIN` gives related queries one catalog/data snapshot. Tests retain old definitions,
columns, labels and rows across writer commits, then observe new state after `COMMIT`
in the same ordinary process. Prepared statements are also exercised. Autocommit
statements can observe different completed publications.

## Discovery and semantics

`discovery.columns` enumerates exact relation spellings, column names/types/order,
robot keys/labels, field/source IDs, declared types and original field metadata.
`discovery.identities` gives immutable keys, preferred names and directly resolving
retained aliases. `discovery.sessions` gives dynamic session labels;
`discovery.sources` supplies original/retained provenance and decoder information.
`discovery.signal_fields` exposes canonical mapping membership and aliases.
`discovery.contract` specifies versions, microsecond units and raw/analytical semantics;
`discovery.publications` exposes per-robot generator and definition fingerprints.
Native `information_schema.columns` and `duckdb_views()` enumerate the stored views.

Each raw row represents one original observation. Preserve repeated values and equal
timestamps; `source_sequence` orders observations within one source. Integers/lists
retain native types, opaque unsupported raw types remain BLOBs, and unobserved fields
are null on that row. There is no raw carry-forward, cross-source ordering, alignment
or continuity inference. Empty readable observation views publish seven metadata columns; readable signal
views publish eight. Both have zero rows. Adding fields extends the publication atomically with imported data.

Publication generates only the affected robot. Labels join authoritative metadata
dynamically. Imports, naming aliases, SQL definitions, discovery and markers commit
together; rollback preserves the previous complete publication. Uncertain commit
reconciliation verifies source membership, authoritative generated definitions,
stored SQL hashes, and published column discovery before reporting success.

## Application compatibility and interpretation

`raw.robot_<id>` and `analytical.robot_<id>` are durable relations with the legacy
column order, names and types. Application `memory.raw` and `memory.analytical`
wrappers use only `SELECT * FROM lake.<schema>.robot_<id>`. The retained
`memory.observations.<alias>` and `memory.signals.<alias>` wrappers likewise select
directly from the matching durable readable relation. These four wrapper families
exist for historical SQL, including explicit `memory` qualifiers; user SQL is never
rewritten and query history retains the submitted text. No wrapper computes values.

Ordinary schema-qualified queries bind directly to the durable catalog. Only explicit
`memory` references create the compatibility wrappers. Read snapshots validate native
stored SQL and the ordered column manifest against their publication fingerprint;
they never invoke the publisher's semantic generator or rebind every unused view. Missing or modified views
fail explicitly. Mapping changes publish affected robot definitions in the same
transaction. Alignment joins authoritative segment/alignment tables dynamically.
Use `BEGIN`/`COMMIT` around related external queries to retain one interpretation.
`signals` contains sample-driven carry with field/source/sequence/source-time/
session-time origins. Unknown alignment, reset boundaries and competing origins
remain meaningful nulls; cross-source carry is strictly earlier and bounded by
established alignment evidence. See `discovery.contract` and `discovery.columns`.

Story 3.14 measurements are logged separately for publisher DDL, application
snapshot validation/preparation, and fresh external attach/bind/query in the
verification logs referenced by its plan. Runtime hashes above are unchanged.

The publisher validates each definition and records its native column types before
commit. Each carry calculation uses a separate materialized CTE over shared events;
a private event identity preserves row multiplicity when the results join together.
Carry predicates, tie ranking, ambiguity rules and all exposed columns are unchanged.
This bounds wide-schema planner expansion without client-specific optimizer settings.


### External reader retention (Story 3.15 development policy)

Maintenance removes only recognized unpublished staging files. It never expires
DuckLake snapshots or deletes derived files, including engine-scheduled obsolete
files. The JSON report keeps `expired_snapshots` and `removed_derived_files` at
zero and reports `retained_snapshots`, `retained_derived_files` and
`retained_derived_bytes` (regular files under data, logical lengths, excluding
links/reparse points). Unknown entries and originals remain untouched. Reclaimed
bytes refer only to staging. Storage can grow without a bound; elapsed retention
and Hawk Scope locks do not establish that unregistered readers have finished.

Library reset is refused with `external_reader_safety` before creating a reset
marker or deleting files, including incompatible and interrupted libraries. Use a
new library directory and import original logs. Destructive offline maintenance
requires all external clients to be closed and a supported offline procedure;
there is no force flag or operator assertion that bypasses this guard. Upgrade,
archive and repair procedures remain Story 3.16 work. Never delete library files
manually while clients may be using them.

Native clients should use BEGIN/COMMIT for a consistent multi-query snapshot.
Interrupt cancels a query; explicitly ROLLBACK the transaction before reuse.
Closing a connection releases its transaction. This remains development evidence,
not an external-support rollout.

Focused Windows verification commands, executed counts, source fingerprints and
supporting logs are recorded in
[`story-3.15` evidence](../_bmad-output/verification/story-3.15/commands.json).

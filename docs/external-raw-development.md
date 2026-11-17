# Direct raw SQL development contract

This is a development-only interface for disposable new libraries. External support
remains gated on Stories 3.15 and 3.16 (reader-safe maintenance, upgrades and archives).
Do not use this recipe with a user's existing library, run destructive maintenance,
or replace a directory while external readers are attached. Analytical views remain
application-generated until Story 3.14.

New libraries use metadata schema **9**, public contract **1**, generator **1**.
Old Hawk Scope writers accept only schemas 5–8 and therefore reject these libraries.
Existing schemas 5–8 remain application-readable and are never silently upgraded.
They have no direct raw publication guarantee. Backup and regeneration reject schema
9 until their later lifecycle integration; keep the library and originals intact.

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
SELECT schema_version FROM analysis.catalog.library; -- require exactly 9
SELECT * FROM analysis.discovery.contract;           -- require contract/generator 1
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
`telemetry`, `catalog`, `observations` and `discovery`. Native DuckDB ambiguously binds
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
`discovery.contract` specifies versions, microsecond units and sparse raw semantics;
`discovery.publications` exposes per-robot generator and definition fingerprints.
Native `information_schema.columns` and `duckdb_views()` enumerate the stored views.

Each raw row represents one original observation. Preserve repeated values and equal
timestamps; `source_sequence` orders observations within one source. Integers/lists
retain native types, opaque unsupported raw types remain BLOBs, and unobserved fields
are null on that row. There is no raw carry-forward, cross-source ordering, alignment
or continuity inference. Empty robots publish seven typed metadata columns and zero
rows. Adding fields extends the publication atomically with imported data.

Publication generates only the affected robot. Labels join authoritative metadata
dynamically. Imports, naming aliases, SQL definitions, discovery and markers commit
together; rollback preserves the previous complete publication. Uncertain commit
reconciliation verifies source membership, authoritative generated definitions,
stored SQL hashes, and published column discovery before reporting success.

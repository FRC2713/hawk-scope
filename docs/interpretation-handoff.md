# Interpreted comparisons: Epic 4 handoff

This is the current contract for the delivered catalog, mapping, alignment and
query increment. The chronological [catalog handoff](catalog-handoff.md) retains
historical evidence. The supported contract is **metadata schema 16, typed-payload
layout 1, SQL contract 4, generator 4, archive format 6**. Earlier metadata and
archives are rejected without mutation or conversion. There is no upgrade command
or automatic migration. See [knowledge handoff](knowledge-handoff.md) for knowledge
storage and [the direct SQL guide](external-raw-development.md) for repair and restore.

## Discover before querying

Both desktop and CLI call the same GUI-independent `Library` services. CLI
responses have `api_version: 1`, `ok`, and `data` or `error`; exits are 0 success,
1 operation failure, 2 argument error and 130 cancellation. Batch errors retain
ordered per-file results in `error.details`; committed siblings survive failure.

Use `schema --robot ID` and `catalog fields|signal_names|alignments --robot ID`.
The returned tables provide exact relation and column identifiers. Fields expose
`relation`, `column_name` and `logical_type`. Signal names supply the canonical
signal ID, revision, declared type, canonical name and each available name.
`names discover` gives the readable `signals` names, each with its
`<name>_origin_time_us` column. Quote SQL identifiers by doubling
embedded double quotes. Do not derive identity from labels or construct columns
from a renamed field. Unknown identifiers fail; SQL predicates alone select data.

Raw relations preserve each observation, source timestamp, sequence and typed
value. `epochs` and `signals` have robot, session and source keys,
`source_time_us` and `session_time_us`; offsets, methods and uncertainty are in
`catalog.alignments`. Sessions remain separate
timelines; comparisons must explicitly project, UNION or JOIN them. Catalog
selection is not an implicit SQL filter. SQL without ORDER BY promises no order.

`epochs` and `signals` have one row per source timestamp; the last value by
source sequence wins at a timestamp, and `observations` keeps every value.
Averages over them are per epoch. Each source file has one continuous clock:
neither WPILog nor Hoot restarts its clock inside a file, and Hoot logs store
frames late (seconds late on a CANivore). Local carry follows source time within
the robot/session/recording/source, so a late value takes its place by time.
Outer time filters retain needed predecessors. No resampling or expiry is
implicit. A value and its origin time travel together; absent values have absent
origins. Compute local age from source time minus origin time.

## Names and reviewed placement

`robot signal --robot ID create|edit|list|remove` and desktop **Add shared name** /
**Edit shared names** use explicit direct field associations. Edits replace the
full name/alias/membership set and require the expected revision. Removal requires
the signal ID as confirmation. Mapped columns require the same SQL type. Units and meaning remain recorded metadata.
There is no fuzzy matching, alias chain, conversion or cross-robot association.
All discovered names return the same value and actual origin. Raw data is unchanged.

The first supported WPILog 1.0 or Hoot 19 source establishes the session reference.
The reference source has offset zero without subtracting file start. Other sources
retain null shared placement until evidence places them. WPILog epoch anchors (the
smallest delay) or enable transitions matched within 100 ms at a unique offset can
establish automatic offsets; headers and filenames cannot. `catalog.alignments`
records the measured residual and uncertainty, about 20–35 ms for transitions on
real matches; it is the evidence's spread, not absolute timing accuracy. `signals` never carries
across sources. The agent guide's cross-source query takes a strictly earlier
value inside the overlapping time ranges of placed sources. Unknown alignment, and
different values from several sources at one time, give null; equal values at one time
give that value.

For a correction, use `alignment-preview --request request.json --output review.html`
then `alignment-apply --artifact review.html --digest DIGEST`. Target/reference
must belong to the same session. The request names source/field and
reference source/field plus a `manual_offset`, `manual_event` or
`correlation` proposal. See [README examples](../README.md#preview-and-apply-an-alignment-correction).
Preview writes an offline report outside the library, without changing placement.
Review its observations, before/after placement, method, warning and digest. Apply
checks the report and explicit digest against current inputs; `stale_candidate`
requires a fresh preview and review. A digest verifies integrity/selection, not
authorship. Manual/correlation placement leaves uncertainty and residual null and
permits source-local carry only. Explicit alignment
recomputation/reference selection clears corrections. Regeneration retains them.

## Query results and snapshots

Results contain ordered `columns` (`name`, `logical_type`, `encoding`), row arrays,
`complete`, optional `limit_reason`, `snapshot_id` and `run_id`. Duplicate labels
are retained. BIGINT/UBIGINT/HUGEINT/UHUGEINT/DECIMAL use exact decimal strings;
BLOB uses base64, lists preserve element encodings, null is JSON null, and
nonfinite floats are `NaN`, `Infinity`, `-Infinity`. Unsupported lossless types
fail. Preserve these encodings in Epic 4; never round integers through a float.

Telemetry, mappings, alignment and durable analytical views use the same
starting snapshot. Later imports/edits do not alter a running or retained result.
An explicit rerun sees committed changes. Desktop retains changed-catalog notices
and Previous result behavior. Old snapshot, observation age and unknown timing
uncertainty are different facts. Do not append hidden attribution to arbitrary
user projections or aggregates; select it explicitly when comparing.

One read-only SELECT/WITH is supported. Mutation, external access and extension
loading are rejected; this is not a hostile-SQL security sandbox. Defaults remain
10,000 rows/16 MiB, maxima 1,000,000 rows/64 MiB; SQL/request inputs are bounded.
Query/discovery default to 120 seconds, lifecycle/import operations to 1800 seconds,
with five-second lock waits. Native query memory is 2 GiB/four threads. Preserve
cancellation, explicit truncation and error envelopes; delivery checks use tiny
fixtures with stricter 30-second command deadlines, not changed product limits.

## Recovery and package evidence

Regeneration uses hash/length-verified managed originals, retaining source/field
identities, mappings, placement, provenance and raw timestamps. Archive 6 includes
all application tables and referenced originals with logical types/counts/hashes.
Restore validates into a new library using matching DuckDB/DuckLake/SQLite runtime
versions. Preserve the current schema, layout and archive format and extend round-trip tests when
adding durable data. Future durable objects/files need explicit archive coverage.
Do not delete original or lock files manually. Maintenance is not corruption repair.

Build and package, then execute the scripts from a package outside the checkout:

```powershell
cargo build --locked --features desktop
python scripts/package_application.py --binary target/debug/hawk-scope.exe --output C:\delivery\hawk-scope
powershell -NoProfile -File C:\delivery\hawk-scope\verification\verify-installed.ps1 -PackageDirectory C:\delivery\hawk-scope -EvidenceDirectory C:\delivery\catalog-evidence
powershell -NoProfile -File C:\delivery\hawk-scope\verification\verify-comparisons.ps1 -PackageDirectory C:\delivery\hawk-scope -EvidenceDirectory C:\delivery\comparison-evidence
```

All output destinations must be new. Comparison verification clears/restores
`HAWK_SCOPE_RUNTIME`, checks packaged hashes, runs from the evidence directory,
and uses the adjacent runtime. Each child has a 30-second process deadline. Three
normal-import synthetic WPILogs create two sessions: old-name A, reference B and
renamed target C in session B. Nine observations exercise exact integers,
equal-time updates, local carry, late values, aliases and reviewed -100 us placement.
`comparison-expected.json` is an independent literal oracle; only identity tokens
are substituted. Complete selected raw/analytical rows are checked before/after
preview, stale refusal and apply. Full rows, names, placement and original hashes
are also compared through regeneration and backup/restore with external inputs
renamed unavailable. This is semantic-fixture evidence, not real-capture accuracy.

`operations.json` retains command arguments, library, responses and durations;
SQL, request JSON and HTML reports remain beside it. `verification.json` records
canonical packaging revision, dirty-source flag, executable/manifest/fixture hashes
and scope. The manifest hashes every bundled file. Retain the manifest with the
artifact: a revision alone cannot identify a package built from modified sources.
CI uploads comparison evidence and preserves Windows-default and opt-in Linux x64 /
Apple Silicon release jobs. No Linux/macOS execution is implied by Windows evidence.

## Person-performed native acceptance (pending)

Automated CLI checks do not complete story 3.7. A person must record tester, date,
package-manifest hash, OS, display scaling and per-step results/evidence in the
generated `native-acceptance.json`. It starts pending with empty tester/results.
Network isolation, clean-host status and other-platform execution must be recorded
separately as exercised or not exercised, never inferred from relocation.

1. Run the bundled checks above. Open the generated `review.html` in a browser;
   review the proposed -100 us offset and unknown uncertainty. `stale-review.html`
   is the intentionally refused earlier artifact; operations retain its refusal.
2. Launch `C:\delivery\hawk-scope\hawk-scope.exe --library C:\delivery\comparison-evidence\library`.
   In Catalog, select Comparison and browse Session A and Reviewed session B.
   Inspect old/new field bindings, shared names, target placement/warnings and
   distinct recordings. Verify no UI suggests that the sessions share a clock.
3. In SQL, paste `comparison.sql`. Confirm nine rows against the bundled oracle,
   including exact `9007199254740993`, target session times -98/-97/10/20 after
   review, null uncertainty, and target late values at source times 2 and 3 first.
   Inspect/copy the exact integer cell. Run `raw-comparison.sql` and confirm target
   raw times remain 110/120/2/3. Run either alias SQL and compare values/origins.
4. Keep a result open, edit a shared name through field details, and confirm the
   retained result/Previous result behavior and changed-catalog notice. Explicitly
   rerun to discover the edit. Record the deliberate change separately from the
   frozen automated evidence; use a disposable library copy if repeating recovery.
5. Close/reopen the desktop with `restored-library` from the evidence directory.
   Run the original comparison SQL and confirm restored names, placements and
   exact results. Check Catalog/SQL navigation and visible error/truncation states.
6. Record pass/fail and evidence for each step, including launch/close/reopen and
   report review. Report any failure without replacing literal expectations.
   Human acceptance remains pending until this record is supplied and accepted.


Explicit desktop/CLI queries now retain execution history; internal reads do not.
See [history handoff](history-handoff.md) for independent save outcomes, bounded
search, safe draft reuse, owner-lock recovery, and retry-input backup coverage.

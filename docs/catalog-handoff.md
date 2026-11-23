# Offline catalog delivery and epic 3 handoff

For the current metadata 12/layout 1/archive 6 development contract, use the
[direct SQL guide](external-raw-development.md) and Story 3.16 section below.
The [interpretation handoff](interpretation-handoff.md) covers Epic 4 delivery.
The sections below are chronological evidence; older compatibility versions and the removed one-time rebuild example are historical. Use the current contract above for operations.
Story 3.7 person-performed native acceptance remains pending.

The integrated Windows delivery candidate is verified by the bundled
`verification/verify-installed.ps1`. Automated CLI evidence does not establish
native human desktop acceptance, network isolation, or a clean relocated host.
The historical story 2.1 acceptance in `runtime-baseline.md` covers the opening
tracer only. **Story 2.11 is accepted:** on 2026-11-12 the user confirmed all
remaining checks passed and the evidence is sufficient for completion. This is
user-reported acceptance, separate from the automated results below.
Linux x64 and Apple Silicon remain supported package targets;
installed execution on those platforms is a release-preparation obligation.

## Repeatable packaged verification

Build the desktop binary, assemble a new package, and run the verifier with a new
evidence directory. Use absolute paths for private inputs. The script clears and
restores `HAWK_SCOPE_RUNTIME`, changes its working directory to the evidence
folder, and uses only the executable and runtime next to it. For stronger relocation
evidence, copy the package outside the checkout and run there; use a new directory
outside the checkout for evidence as well.

```powershell
cargo build --locked --features desktop
python scripts/package_application.py --binary target/debug/hawk-scope.exe --output target/story-2-11-windows-candidate
powershell -NoProfile -File C:\delivery\hawk-scope\verification\verify-installed.ps1 -PackageDirectory C:\delivery\hawk-scope -EvidenceDirectory C:\delivery\catalog-evidence
```

`verification.json` records runtime diagnostics (actual SQLite 3.54.1 and WAL),
executable and fixture hashes, scope and acceptance gaps. `operations.json`
records each invocation, exit code, response and elapsed seconds, including
expected failures. Every installed command has an explicit 30-second deadline
and a measured 30-second wall-time assertion. These tiny-fixture budgets do not
change runtime defaults: query/discovery 120 seconds; import, review, execution,
regeneration, backup, restore and maintenance 1800 seconds; lock waits at most
five seconds. Query defaults are 10,000 rows/16 MiB, maxima 1,000,000 rows/64 MiB;
SQL/manifest input is limited to 1 MiB. Native query memory is 2 GiB/four threads.

Named fixtures and assertions:

- Generated `acceptance.wpilog`: six observations; PACKAGE-CHECK match 5;
  equal-time `/value` updates retain decimal strings `9007199254740993`, `42`;
  `/opaque` bytes `00 ff 01` return base64 `AP8B`.
- Bundled `synthetic-two-double.hoot`: public tiny synthetic Hoot input;
  mixed intake, explicit practice destination, Hoot-only second robot, duplicate
  permission and retry checks. Exact ordered raw rows, fields, stable source
  identity/hash/path, sessions, recordings and provenance are compared across
  regeneration, backup/restore and maintenance. Managed originals are hash checked.
- Generated `mixed-values.wpilog`: the six-observation WPILog plus a seventh
  integer observation `43`; imports alongside fresh Hoot in a mixed batch.
- Generated `invalid.wpilog`: deliberate decode failure; committed siblings
  remain and retry reports duplicate skips with the same source IDs.
- Optional `-PrivateHoot PATH` and/or `-PrivateWpilog PATH`: bounded local Q48 inputs
  (81,920-byte rio Hoot and 1,507,328-byte WPILog). Each uses its own 30-second
  command budget. These are loose-input smoke
  checks, not an intact native run/replay capture. Originals are never modified;
  private evidence/libraries are local only and must not be uploaded or bundled.
  The separate ignored `small_real_hoot_matches_raw_reader` test compares each
  supported observation against the pinned Hoot reader. Large Q5/practice oracle
  execution is intentionally unnecessary for unchanged decoders.

The synthetic input copies are renamed before regeneration so the recorded
external import paths are unavailable. Backup restores into a new separate
library. Existing concurrency, regeneration, batch-review, backup and maintenance
process tests provide snapshot publication, cancellation, bounded waits, injected
failure/recovery and retention coverage; the package script does not duplicate
fault injection. A successful verifier run is automated installed CLI evidence.

## Local automated evidence, 2026-11-12

The sequential Windows checks passed: 85 core/integration tests (two expected
private ignores), 52 desktop library tests, and the explicitly enabled small Q48
Hoot raw-reader oracle (7.47 seconds). The desktop build and Python syntax check
passed. Source and artifact logs are retained under `target/story-2-11-*`.

The first relocated package run passed the synthetic integrated lifecycle checks,
then the optional combined private Q48 pair hit its 30-second command deadline.
Hoot committed 6,551 observations; WPILog timed out. A separate WPILog attempt
also timed out (30.41 seconds). That private WPILog installed budget is **not
passed**; do not infer performance for it from the smaller Hoot smoke. The final
verification selects only the bounded real Hoot fixture; no limits were raised.
The reviewed verifier subsequently passed 89 operations (maximum 4.17 seconds).
On 2026-11-12 the user confirmed "all of those passed, this is enough evidence
mark it as complete and commit". This closes the human Windows acceptance gate
and accepts the disclosed evidence as sufficient. Historical timeout results
remain unchanged; no new timed WPILog or agent-operated native/offline/clean-host
run is claimed. The reviewed ZIP and its recorded hashes remain unchanged.

## Contracts for epic 3

The GUI-independent `Library` core owns durable changes. Library schema 2 uses
DuckLake application tables and fixed-width, typed robot-specific telemetry, retained byte-identical
originals, stable robot/session/recording/source/field identities and explicit
source provenance. Metadata labels never align clocks or merge recording runs.
Desktop and CLI open only metadata schema 2 with typed-payload layout version 1.
The versions are checked independently; startup loads catalog metadata without
telemetry scans or rewrites. Older libraries require reimporting original logs.
The one-time `rebuild_library` example verifies originals, reconstructs Hoot runs,
imports through normal APIs, and checks source coverage/counts before an optional
archive-and-replace cutover. See README for recovery details. Import deduplication
runs after hashing and before decoding, with a writer-lock recheck. Cancellation
interrupts SQL and rolls back the current source while retaining completed sources.
Only an explicitly declared run directory groups Hoot bus files. Cross-robot
identical content requires explicit permission; same-robot retries skip it.

Discover `catalog robots|sessions|recordings|sources|fields|source_provenance` and
`schema --robot ID` before constructing SQL. `memory.raw.robot_ID` exposes
`_hs_robot_id`, `_hs_session_id`, `_hs_recording_id`, `_hs_source_id`,
`_hs_source_sequence`, `_hs_source_time_us` and discovered typed field columns.
Raw observations preserve multiplicity, timestamps and values without resampling,
aggregation or clock alignment. Order within each source by source sequence;
SQL without ORDER BY has no ordering contract. Unsupported frames and recovered
tails remain diagnostics rather than a claim of complete CAN decoding.

`Snapshot` pins a transaction and publication sequence; existing readers retain
old rows during atomic publication. Each query connection uses a private directory
under the system temporary folder for DuckDB spill, with a 10 GiB disk limit and
the existing 2 GB memory limit. The directory is removed after the connection
closes, including query failures; abrupt process termination may leave temporary
files. Limits apply per connection, not across all concurrent queries. Views
remain SQL definitions rather than persistent copies of their results.
`QueryResult` contains ordered column
`name`, `logical_type`, `encoding` descriptors, row arrays, `complete`,
`snapshot_id`, `run_id`, and an optional `limit_reason`. Duplicate column labels
are retained. BIGINT/UBIGINT/HUGEINT/UHUGEINT/DECIMAL are decimal strings, BLOB is
base64, lists retain element encodings, null is JSON null, nonfinite floats are
`NaN`, `Infinity`, `-Infinity`. Unsupported lossless types fail explicitly.
Clients must display truncation and retain execution identities. One analytical
SELECT/WITH is accepted; mutation, extension loading and external access are
rejected. This boundary is not a hostile-SQL security sandbox.

CLI envelopes have `api_version: 1`, `ok`, and `data` or `error`. Exit codes are
0 success, 1 operation failure, 2 invalid arguments, 130 cancellation. Batch
partial failures carry ordered per-file results in `error.details`; inspect them
before retry. Review publishes no sources. Freeze returned requests (including
`run_expanded`) before execution. Robot-bound permission and destination choices
must stay tied to their reviewed targets. Practice edits replace name and tags;
competition metadata is protected. Full examples and command options are in README.

Regeneration verifies retained hash/length, uses managed originals only, and
preserves identities, provenance, field bindings and associations. Compatibility
is schema 2/current decoder semantics, WPILog 1.0 and Hoot compliancy 19; this is
not migration or missing-schema recovery. Maintenance takes exclusive lifecycle
before writer locks and preserves all snapshots, derived files and originals;
partial unpublished staging cleanup can be committed and safely retried. Never manually delete lock files or originals.

Archive format 1 exports all application tables and referenced originals with
logical types, row counts, lengths and hashes. Restore verifies into a new library
and accepts schema 2 with matching DuckDB/DuckLake/SQLite runtime versions.
Older formats must be recovered from original logs. Future
epic 3 entities must live in application tables and add recovery round-trip tests
for their types/relationships. New durable file conventions or database objects
(constraints/defaults/views/sequences) require explicit archive coverage/version
work. Do not infer automatic recovery support from table enumeration alone.

## Native Windows acceptance checklist - user accepted 2026-11-12

The user confirmed this acceptance work passed on 2026-11-12. No additional
host details or measurements accompanied that confirmation. Keep this checklist
for future verification; record tester/date, package hashes, OS, scaling, paths,
results and durations when repeating it. Use disposable libraries/destinations
and retain source originals.

1. Copy/extract the candidate outside the checkout. Clear runtime overrides;
   disconnect networking and record how isolation was established. Launch the
   packaged desktop with a new library; record whether this is a development
   host or a host without Rust/source checkout/development runtime.
2. Create two robots; import mixed WPILog/Hoot inputs. Review destinations,
   robot-bound duplicate choices and exclusions. Hide/reopen the import window;
   confirm choices survive. Exercise a partial failure and retry, retaining results.
3. Browse robot/session/recording/source/field details. Check robot isolation,
   explicit Hoot recording boundaries and provenance. Name/tag a practice,
   search it, and confirm competition metadata is protected.
4. Run discovered raw SQL; inspect/copy exact integer and opaque cells, equal-time
   observations and a visibly truncated query. Keep the UI responsive during work.
5. Close/reopen the installed application and library; verify catalog metadata and
   raw results. Use Library details to copy/open the actual folder and inspect size.
6. With external input copies unavailable, use packaged CLI regeneration,
   backup/restore into a separate library and maintenance. Open the restored
   library in desktop and verify preserved data/metadata. Do not move private originals.
7. Record every step as pass/fail with evidence. No automated run substitutes for
   this human gate. Intact native run/replay and large-log evidence remain distinct
   from constructed fixtures and this small acceptance journey.

Before release, dispatch the full Windows/Linux x64/Apple Silicon matrix, verify
actual runtimes and installed desktop journeys on each supported platform, and
record offline/relocated-host results separately. Windows development checks do
not imply those release checks have passed.

## Story 3.1 interpretation extension (2026-11-13)

The preceding Epic 2 versions and acceptance results are historical evidence.
Current writes use metadata schema 3, typed-payload layout 1 and archive format 2.
Schema 1/2 libraries and older archives require original-log recovery; there is no
silent interpretation migration. Session references are application-table records,
validated and preserved by regeneration and backup/restore.

Shared discovery now supplies `memory.analytical.robot_ID`, typed columns and
`f_ID_origin_sequence` / `f_ID_origin_time_us` alongside unchanged raw names.
Every supported WPILog observation remains an event; decoder sequence orders equal
times. Carry partitions include robot/session/recording/source/segment; timestamp
regression starts an empty segment before the regressing observation. Outer SQL
filters preserve predecessors. Origins identify the contributing observation;
there is no expiry, resampling, name-based mapping or inferred file synchronization.

The first committed WPILog 1.0 in a session declares its local reference. Segment zero
retains original source time as session time with offset zero and method
`source_reference`; measured uncertainty stays null. Other sources/reset segments
have unknown shared placement. Hoot retains raw access and unknown alignment.
Query views and reference metadata are read from the same pinned snapshot.

The independent expected manifest is `tests/fixtures/interpretation-expected.json`.
Its story-era `verify-interpretation.ps1` was removed in story 3.17; the integration
tests run the current manifest. Native Windows
agent-operated smoke and automated results are recorded in the story plan; neither
substitutes for the later human installed acceptance gate.

Story 3.1 development verification completed on 2026-11-13: native Windows smoke
using `target/interpretation-20261113-205413/library` passed discovery, two-session
raw/analytical results, exact integer inspection and Catalog/SQL navigation.
Formal Quick review found one unsupported-reference-version publication defect;
the WPILog 1.0 guard and regression resolved it, with no remaining findings or
deferrals. Post-fix verification passed 109 tests, the desktop build and bounded
CLI verifier. Screenshots and measurements are recorded in the story plan.

## Story 3.2 equivalent field names (2026-11-13)

The preceding versions and acceptance results remain historical. Current writes
use metadata schema 4, typed-payload layout 1 and archive format 3. The direct
application tables `signals`, `signal_fields` and `signal_aliases` preserve stable
signal IDs, revisions and original source bindings. Older schemas/archives are
rejected; recover their original logs with a compatible application.

Desktop field details and `robot signal --robot ID create|edit|list|remove` share
transactional operations. Edits replace all associations and require the expected
revision; removal additionally requires the identified signal ID as confirmation.
Exact recorded paths reuse signal identities across files for each robot. Hoot identity includes the bus and device. Explicit mappings across paths require matching SQL types. Each source retains the original units, metadata, type, and declaration.

`schema` and `catalog signal_names` expose all analytical names and exact
`_origin_field_id`, `_origin_sequence`, `_origin_time_us` columns. All names share
one carried observation selected before the existing continuity windows. Source
sequence resolves competing bindings and equal times; reset/session/source
boundaries remain intact. Raw relations and telemetry are unchanged. Views read
mapping metadata from the query's pinned transaction, including lazy preparation.
Regeneration preserves bindings; backup and restore validate relationships and
semantic/namespace compatibility. Desktop retains failed/conflicting drafts and
requires explicit reruns; it does not refresh existing query results automatically.

Bounded synthetic acceptance lives in `tests/integration/mappings.rs`, the CLI shared-name
journey and the rendered desktop shared-name interaction test. These cover exact
integers, ten alias origins, two sessions, competing bindings/reset, stale edits,
confirmed removal and recovery. Human installed delivery remains story 3.7.

## Story 3.3 compatibility policy (implementation)

Schema 5 and archive format 4 add `source_segments`, `alignment_settings` and
`alignments` as ordinary application tables. Older schemas and archives require original-log recovery;
there is no implicit migration. Segment placements and their evidence are part of
the telemetry publication transaction, and archives retain them with stable IDs.

Alignment accepts at least two valid anchors with exactly zero spread in
epoch-minus-source, or at least three genuine direction-matched transitions with
one unique exact offset. Valid contradictory anchors prohibit transition fallback.
Measured residual is separate from unknown absolute uncertainty. A reference is
relative identity, not measured synchronization. The named synthetic fixtures in
`tests/common/alignment_fixture.rs` and literal expectations in
`tests/fixtures/alignment-expected.json` exercise these thresholds; they make no
claim about nonzero real WPILog-to-Hoot accuracy.

`catalog alignments` exposes per-segment evidence and warnings. The `alignment`
command uses the discovery snapshot ID as `--expected-revision` and optionally
selects `--reference SOURCE --segment N`. Both automatic import recomputation and
explicit changes publish with telemetry through serialized transactions. Lazy
analytical views use the reader's same snapshot. Aliases and generated columns
now expose source, field, sequence, raw observation time and session observation
time. External carry is strictly earlier and bounded by established overlap;
competing latest external observations remain absent. Supported Hoot 19 sources
now have source-local analytical rows and may be selected as relative references.

Source continuity is independently retained in `catalog.source_segments` (source,
segment, raw start/end), derived from source order during import/recompute.
Placement must reference exactly these bounds. Startup and recovery validate these
metadata relationships without scanning telemetry; regeneration and archive round
trips preserve them.

## Alignment candidate compatibility and review (story 3.4)

Schema 5/archive 4 retain their table layout. Alignment methods additionally accept
`manual_offset`, `manual_event` and `correlation`, with version-1 candidate evidence
in `evidence_json`. Older applications reject these methods rather than silently
interpreting them; use this application version for recovery of corrected libraries.
Raw timestamps and source segment boundaries never change. Accepted corrections
have unknown timing residual and uncertainty, and cannot grant external carry.
Ordinary imports preserve corrections only while target bounds and reference
placement remain unchanged. Explicit alignment recomputation/reference selection
clears them. Regeneration and backup retain and validate their associations.

The report digest selects exact canonical candidate data, not an authenticated
signer. Apply also requires the exact generated HTML, library identity, revision,
metadata fingerprint and verified inputs. Any intervening catalog mutation requires
a new preview. Reports contain no scripts, external resources or network requests.

## Running queries during publication (story 3.5)

Reader setup acquires shared lifecycle protection before opening or validating its
connection. The existing DuckLake transaction and publication sequence pin telemetry,
field discovery, signal names/bindings and alignment together. Both eager and lazy
analytical views use that connection. Dropping a reader rolls back its transaction
and releases lifecycle protection; cancellation remains effective while waiting for
that protection. No new snapshot store, schema or archive version is introduced.

The independent `tests/common/query_consistency_fixture.rs` oracle uses two
observations per source. A third normal import, replacement of the `speed` binding
from x to y and `old_speed` alias with `new_speed`, and an accepted -100 us manual
correction commit while readers are held. Ordered assertions include robot, session,
recording and source attribution, source sequence, original and session times,
unknown uncertainty, and every selected value's source/field/time origin. Old readers
retain four rows and four source fields; explicit reruns see six rows and seven
fields. Removed aliases fail explicitly with the existing execution error identities.
Stale mapping/alignment/candidate requests and cancelled mutations leave the current
publication sequence and rows unchanged.

Evidence is deliberately separated by adapter:

- `combined_publication_preserves_eager_and_lazy_interpretation` uses held core
  snapshots and an actual CLI executable import, followed by normal mapping and
  candidate APIs. It checks literal results before and after publication, names,
  identities, rejected writes and exclusive lifecycle acquisition after reader drop.
- `dispatched_cli_query_retains_starting_interpretation_and_cancel_identity` uses
  the real argument parser, query dispatch and JSON envelope in process, with a
  test-only executor pausing a real pinned snapshot. Its subsequent query uses the
  executable. It checks old/new literal rows and run/snapshot IDs, and pinned
  cancellation's exit 130 envelope and lifecycle release. This does not claim a
  paused executable process or operating-system Ctrl+C test.
- `rendered_query_retains_snapshot_across_combined_changes_and_cancellation` drives
  rendered Run, Catalog Refresh and Cancel actions with real desktop workers. It
  checks retained literal rows, the changed-catalog notice before explicit rerun,
  new execution identity, Previous result after cancellation, and lifecycle release.
  Test-only rendezvous signals after pinning or actual lifecycle lock contention;
  cancellation must finish within two seconds. There is no production environment
  hook or timing-dependent large query.

These are constructed Windows development tests, not native installed human
acceptance, real-capture alignment accuracy, or Linux/macOS runtime evidence.
Human installed acceptance remains story 3.7. Existing tests continue to cover
query limits, exact encodings, truncation and individual mutation/recovery cases.


### External reader retention (Story 3.15 development policy)

Maintenance removes only recognized unpublished staging files. It never expires
DuckLake snapshots or deletes derived files, including engine-scheduled obsolete
files. The JSON report keeps `expired_snapshots` and `removed_derived_files` at
zero and reports `retained_snapshots`, `retained_derived_files` and
`retained_derived_bytes` (regular files under data, logical lengths, excluding
links/reparse points). Unknown entries and originals remain untouched. Reclaimed
bytes refer only to staging. Storage can grow without a bound; elapsed retention
and Hawk Scope locks do not establish that unregistered readers have finished.

On the desktop, confirm **Delete library** to clear an incompatible library and start with an empty catalog in the same folder. Close external clients first. Deletion waits for Hawk Scope operations and preserves unrelated files and original logs outside the library.

Native clients should use BEGIN/COMMIT for a consistent multi-query snapshot.
Interrupt cancels a query; explicitly ROLLBACK the transaction before reuse.
Closing a connection releases its transaction. This remains development evidence,
not an external-support rollout.

Focused Windows verification commands, executed counts, source fingerprints and
supporting logs are recorded in
[`story-3.15` evidence](../_bmad-output/verification/story-3.15/commands.json).

## Durable publication recovery (story 3.16)

The current development target is metadata 12 / typed-payload layout 1 / SQL contract 2 / generator 2 / archive 6. Only these versions are supported. Earlier metadata and archives are rejected without mutation or conversion. The upgrade command and temporary memory SQL wrappers have been removed; maintained callers use durable relations directly. Discovery exposes no legacy compatibility fields.

`repair` rebuilds missing or corrupt owned definitions and validates a fresh connection before success. Repeated successful calls preserve identity and publication sequence. Reads never run recovery implicitly. Archive 6 requires metadata 12 and reconstructs definitions from authoritative naming, mapping, alignment and telemetry tables in private staging, then atomically publishes only to an absent destination. Unknown public-name objects are never taken over; restore rejects unsupported versions and invalid paths/hashes/runtime.

Routine maintenance retains historical snapshots and files. This is Windows development evidence only; installed release-platform acceptance and full epic regression remain deferred. See [the direct SQL guide](external-raw-development.md) for native-client preflight, exact runtime compatibility and recovery diagnostics.

## One clock per source file (story 3.17 follow-up)

The current development target is metadata 14 / typed-payload layout 1 / SQL contract 4 / generator 4 / archive 6.

Earlier stories split a source into continuity segments whenever a value's time was earlier than the one before it in
the file. Neither WPILog nor Hoot restarts its clock inside a file: WPILog uses the roboRIO's FPGA clock, which only
resets on a reboot that ends the file, and a Phoenix logger restart writes a new Hoot file. Hoot logs do store frames
late. The full MAREA Q48 roboRIO log has 27,467 late values (up to 1.66 s); its CANivore log has 55,731 late frames (up
to 8 s). Segmenting on them split the 1.6 MB roboRIO log into 2,341 segments and restarted filling at each one.

Each supported source file now has one continuous clock. `catalog.source_segments` and `catalog.alignment_settings`
are removed; `catalog.alignments` has one row per supported source with observations, carrying its session and source
keys, raw time range and placement. `epochs` and `signals` drop `segment_id`; filling follows source time within each
session and source, and the value later in the file wins at equal times. The `alignment` command takes
`--reference SOURCE` without a segment, and candidate requests name sources and fields only. Alignment reads only the
clock and enable evidence fields, in time order, plus each source's time range. Startup validates key bindings, ranges,
reference consistency and one row per source without scanning telemetry.

## Measured alignment tolerance (story 3.17 follow-up)

The current development target is metadata 15 / typed-payload layout 1 / SQL contract 4 / generator 4 / archive 6.

Exact-equality alignment never accepted a real log: WPILog anchors read the wall clock partway through the loop, and
enable edges are logged once per 20 ms loop in a WPILog and once per device in a Hoot log. Each source's epoch offset is
now its smallest anchor, with the drift of later 10-second minima as its uncertainty (startup windows above the median
are skipped; drift above 100 ms is a wall clock step and is refused). Enable transitions come from the WPILog's
`/DriverStation/Enabled` or the Hoot logger's bus-level `RobotEnable` boolean, falling back to per-device enable strings;
edges are merged and glitches dropped within 100 ms, and at least three events well inside the overlap must pair at one
offset within 100 ms. Anchor conflicts no longer block transitions. Measured placements store a non-null residual and
an equal uncertainty; references, manual corrections and correlation keep them null. On six real 2026 MAREA matches the
anchors drifted 3–6 ms and transitions placed every Hoot log with a largest miss of 18–34 ms
([evidence](../_bmad-output/verification/story-3.17/results-3.md)).

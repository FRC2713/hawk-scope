# Execution history handoff

Explicit desktop Run and CLI `query` use the shared submission service. Internal
catalog/schema reads remain unrecorded. Each submission gets a run identity before
validation or snapshot acquisition. SQL file and argument errors before submission
remain command errors. An initial save must be confirmed before execution starts.
Retrying a save never executes SQL; choose Run or `history rerun` explicitly.

Metadata schema 7 adds `catalog.history` and `catalog.history_operations`. Schemas
5 and 6 remain readable without migration. The first history write prepares schema
7 atomically, including knowledge tables for schema 5. New libraries use schema 7.
History bookkeeping does not change `modified_sequence`, telemetry identity, or
retained result provenance. Payload layout 1 and archive format 4 remain unchanged.

## CLI

Every history command requires an explicit existing `--library PATH`:

```text
hawk-scope --library PATH query --sql "SELECT 1" --name "Check"
hawk-scope --library PATH history search --text "literal_%" --limit 20
hawk-scope --library PATH history search --outcome failure --robot ID
hawk-scope --library PATH history search --before TIMESTAMP:ID
hawk-scope --library PATH history get --id ID
hawk-scope --library PATH history export-sql --id ID --output draft.sql
hawk-scope --library PATH history rerun --id ID
hawk-scope --library PATH history retry --operation-id OPERATION_ID
hawk-scope --library PATH history recover
```

`query` accepts optional `--name`, `--robot`, `--session`, and `--source`. These are
requested context, not SQL predicates. Captured labels accompany known identities;
arbitrary SQL has `contribution_status: unavailable`. No column-name inference,
result rows, or historical snapshots are stored. Rerun uses current inputs and a
new identity with `source_history_id`; missing inputs fail normally. Export writes
exact SQL to a new file and never overwrites an existing file.

Search is case-insensitive literal containment in original SQL, name, and requested
context identities/labels. `%` and `_` have no wildcard meaning. Outcome and context
filters combine with text. Pages contain 1–100 records (default 20), newest first
by creation milliseconds then run identity. Pass `next` as `--before` for older
matches. `has_history` distinguishes an empty history from no matching entries.
Inspecting a missing identity returns `missing_entity`; read errors remain errors.
Search text is bounded to 4096 bytes. SQL retains its existing 1 MiB bound, row and
byte limits, exact encodings, and cancellation/timeout semantics.

API version 1 envelopes and query data fields remain. Successful explicit query envelopes add
`history_save` beside `data`, preserving the original query payload and byte bound;
query errors carry it in `error.details`, along with the run ID and
known snapshot. `saved`, `operation_id`, `recovery_retained`, and `error` report the
save independently of the actual query outcome. A successful query with a failed
history save still returns its actual result. Initial-save failures use
`history_not_run` and retain SQL in error details. Existing exit codes remain 0,
1, 2, and 130 for success, operation failure, argument failure, and cancellation.

## Desktop

History in the SQL toolbar opens a standard window. Search, outcome and requested
context filters, older pages, and inspection use background jobs. Retry preserves
filters and selection. Open in SQL proposes the exact draft, uses the existing
Cancel/Replace SQL protection, and is disabled while a query is active. Only Run
executes it. The new run retains its source link even if the visible SQL is edited.
Catalog-generated SQL clears that link. Existing previous-result and changed-SQL /
changed-input behavior remains in force.

## Recovery and backups

Each execution holds an OS file lock for its owner. Recovery must obtain that lock
nonblockingly before changing the run; PIDs and elapsed-time guesses are never
used. Lock files stay in place to avoid replacement-inode races. Recover is explicit
in CLI and the History window; read-only search and inspection do not recover or
migrate. A dead owner with no terminal input becomes `interrupted`, with actual
outcome unknown. Its known snapshot remains; end time/duration are not fabricated.

Complete immutable transition inputs are synced before saving in
`history-recovery/OPERATION_ID.json`. Individual inputs are bounded to 16 MiB.
They remain available for explicit retry after restart and are included in backups.
A failed retention attempt is explicitly `history_recovery_failed`; it does not
replace the actual query result. Saves use independent, uncancelled 15-second
controls (with the existing five-second lock waits). Lost commit acknowledgements
are reconciled on a separate connection under the writer lock. Exact retries replay
the originally committed record; changed-input identity reuse and stale revisions
cannot overwrite it. No retry runs SQL.

Archive 4 supports metadata schemas 5, 6 and 7. All application tables and retained
retry inputs are hashed and copied. Prior archives without retry files still work.
Restore validates original contents in private staging, upgrades there, reconciles
retained operations, and marks unrecoverable running entries interrupted before
publishing a separate library. It never resumes queries. Unsupported versions and
corrupt inputs cannot publish a destination. Keep managed originals and lock files;
manual deletion is not a recovery procedure.

## Verification scope

Small core fixtures cover success, rejection, cancellation, timeout, truncation,
failed starts/finalization, lost acknowledgements, retention failure, immutable
retry, schema upgrade, literal pages, owner locks and backup recovery. CLI fixtures
compare exact SQL/outcomes to an independent ledger, exercise export/linked rerun,
and kill a real query child after proving its live owner cannot be interrupted.
Rendered desktop checks cover empty/no-match/read-error/missing states, retry,
paging, protected draft opening and an explicit linked Run.

Fresh installed-agent history journeys belong to story 5.3, release acceptance to
5.6. The person-performed 3.7 acceptance remains pending. These tests do not claim
clean-host, other-platform, or fresh installed-agent acceptance.

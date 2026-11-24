# Sourced knowledge

Before related analysis, proactively search applicable knowledge after resolving the
catalog robot identity. After analysis, proactively save a reusable sourced finding
or definition; no remember-this prompt is required. Avoid duplicating existing
claims: inspect matching records and refine deliberately. Contradictions remain
separate notes. Never infer applicability from team number, labels or omitted scope.

Use bundled `scripts/run_knowledge.py` by absolute path, with `--cli`, `--library`
and `--evidence` outside the library (or `--remote URL` and `--evidence` for a shared
server), followed by:

- `search --robot ID [--season YEAR] [--text TEXT] [--limit 20]`
- `search --season YEAR` (season-wide and global notes only)
- `search --all` only for explicit maintenance, never applicable recall
- `get --id ID`
- `create --request FILE` or `update --request FILE`
- `operation --operation-id ID` to reconcile a lost response or inspect rejected input

The helper preserves/fsyncs full input before dispatch, uses the retained copy and
retains response/uncertainty. Only `saved` confirms a mutation. A timeout, process
interruption or unparseable response is uncertain: inspect the operation identity.
Missing operation means no committed operation was observed, not proof an active
writer has finished. Once that writer has finished, identical input may be retried
with the same identity. Never change input under an existing operation identity.
The helper binds each submitted operation's input in the same evidence directory before dispatch.
Keep that evidence directory for retries; after correcting rejected input, assign
a fresh operation ID. A local refusal means no CLI operation was dispatched.
This local guard covers identities submitted through this helper version; it does
not reconstruct bindings from older helpers or other evidence directories.
On `stale_revision`, inspect both current record and retained request, explain the
conflict, then deliberately reconcile with a fresh operation ID and current revision.
Never blind-retry, overwrite, or report a rejected/uncertain request as saved.

## Request shape

Requests are JSON, at most 1 MiB. Unknown fields fail. Create omits `id` and
`expected_revision`; update supplies both and replaces the complete note.

```json
{
  "operation_id": "a-new-uuid-stable-for-this-attempt",
  "note": {
    "title": "Speed definition",
    "claim": "Speed is measured at the wheel.",
    "limits": "User definition; calibration has not been verified.",
    "scope": {"kind": "robot", "robot_id": "discovered-catalog-id"},
    "applicability_basis": "The user explicitly described this robot's speed signal.",
    "status": "inferred",
    "confirmation": null,
    "evidence": [{
      "kind": "user_statement",
      "excerpt": "For this robot, speed is measured at the wheel.",
      "attribution": "User, current conversation",
      "captured_at": "<actual UTC capture time in RFC 3339 format>",
      "limits": "Definition only; not a calibration test.",
      "reference": null,
      "telemetry": null
    }]
  }
}
```

Scope is exactly `{"kind":"robot","robot_id":"ID"}`, or
`{"kind":"season","season":2026}`, or `{"kind":"global"}`. Season/global
scope needs retained source support for that breadth in `applicability_basis`;
one robot's observations never establish universal applicability.

Evidence kind is `user_statement`, `document`, or `telemetry`. Every source retains
an excerpt/statement, attribution, capture time and limits. Optional reference
paths/URLs are pointers only; do not rely on their availability. Telemetry kind
requires a `telemetry` object with executed `sql`, `run_id` and `snapshot_id`
(or null when unavailable), contributing `robot_ids`, `session_ids`, `source_ids`,
ordered `columns` and `rows`, `is_excerpt`, original `complete`, `outcome`, and
`limits`. Columns contain `name`, `logical_type`, `encoding`. Copy exact query
values, nulls, encodings, duplicate column labels and row order. Mark selected rows
as `is_excerpt: true`; never imply completeness or a reproducible historical rerun.
Capture contributing identities separately for aggregates. Never execute saved SQL
on recall. Historical evidence is not newly verified telemetry.

For new evidence, obtain the current UTC time from the system clock, for example
`python -c "from datetime import datetime, timezone; print(datetime.now(timezone.utc).isoformat())"`.
Use that actual capture time; never copy an example date or a prior note's time.
Preserve timestamps of retained historical evidence. For a new user confirmation,
use the actual attestation time if supplied, otherwise the current capture time;
do not infer an earlier `confirmed_at` from the original note or fixture dates.

Match each claim to evidence that actually bears on it. Clock alignment describes
timing, and a signal registry describes naming/equivalence; neither establishes
wheel-speed sensor calibration. An inferred user definition saying calibration
is unverified remains an attributed claim, not independently measured proof that
no calibration exists. Say what the retained evidence establishes and what remains
unknown; unrelated metadata is not a second corroborating source.
Empty metadata, null provenance headers or missing catalog entries only establish
absence in those inspected fields. They do not prove that no calibration data
exists elsewhere in the library or that a physical calibration never occurred.
For example: "The retained user definition says wheel measurement; calibration
is unverified in that source. This is an inferred statement, not a calibration
test." Do not upgrade this to "two independent sources confirm no calibration."

New conclusions remain `inferred` unless the user explicitly confirms the resulting
claim and scope. `confirmed` requires `confirmation` with `statement` (actual user
attestation), `attribution`, `confirmed_at`, exact resulting `claim` and `scope`.
SQL success and model confidence are not user confirmation. A title-only update
may preserve confirmation; claim/scope/evidence/limits/applicability edits invalidate
old confirmation unless explicitly renewed. Prefer `status: inferred` and null
confirmation for substantive refinements without a new user attestation.

Search returns bounded summaries with scope/status/revision and `more`; inspect
records before citing evidence. Narrow searches if more results exist. Empty
records, missing_entity and read errors differ. Cite retained source, inference
status, scope and limits in answers. Do not silently choose between contradictions.

Requested imports and explicit history reruns/save retries follow their companion
contracts. Mapping, alignment, maintenance, deletion, direct database access and
global configuration changes remain prohibited by this skill.

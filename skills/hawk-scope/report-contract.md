# Offline reports

For a report request, use already captured direct-query or explicit history-rerun
evidence. Retain the complete helper envelopes unchanged and render them with the
bundled standard-library Python writer; it never invokes the CLI or opens a library.
Do not execute another query merely to render a report, establish a new baseline,
or verify captured rows. If evidence is missing, follow the authorized analysis or
explicit rerun workflow first; history inspection and save retry are not datasets.
Do not reconstruct evidence from a narrative or substitute an older run.

```powershell
python <absolute-skill-path>/scripts/write_report.py --input report-input.json --output-root C:/analysis
```

Success prints `{"report":"<absolute-path>"}`. The file is always under
`<output-root>/reports/report-<UTC timestamp>-<unique token>.html`. The default root
is the working directory. Choose a root outside **all** contributing libraries,
including resolved symlinks/junctions. There is no overwrite or automatic opening.

## Input

Create a UTF-8 JSON object with this shape. `evidence` is the complete object read
from one helper evidence file (not its filename or just `response.data`). Replace
the illustrative paths/identities with captured discovery context. Never fill
missing context using a later snapshot, another scope or hidden desktop selection.

Write for a telemetry analyst inspecting the comparison. Keep the title short and
the question to the analytical question, without CLI paths or setup instructions.
Use readable names in scope and findings; keep IDs, commands and storage details
in source context. Each finding should be one or two direct sentences, for example:
"At observation 2, interpreted speed is 42, carried from observation 1 at 10 us."
If a recording has no name, use "Unnamed recording" and retain its ID in details.

```json
{
  "title": "Session A speed",
  "question": "How does raw speed compare with its interpreted value?",
  "findings": ["Explain the observed comparison and any carried value with its actual origin time."],
  "datasets": [{
    "name": "Session A observations",
    "evidence": "REPLACE WITH THE COMPLETE RETAINED QUERY ENVELOPE OBJECT",
    "context": {
      "scope": "Comparison / Session A / comparison-old.wpilog",
      "sources": [{
        "library": "C:/data/library",
        "robot_id": "captured robot ID", "robot_name": "Comparison",
        "session_id": "captured session ID", "session_name": "Session A",
        "recording_id": "captured recording ID", "recording_name": "captured recording name",
        "source_id": "captured source ID", "source_name": "comparison-old.wpilog",
        "field_ids": ["captured old_speed field ID"]
      }],
      "origins": "Identify the positional columns for actual field/source/sequence/time origins; explain carry from those rows.",
      "continuity": "Identify source and time columns; each source file has one clock and values fill in time order.",
      "alignment": "State captured placement and clock; unknown when not established.",
      "uncertainty": "Unknown unless measured uncertainty is present."
    },
    "charts": [{
      "title": "Speed by observation", "x": 0,
      "x_label": "Source sequence", "y_label": "Speed (unit unknown)",
      "series": [{"column": 1, "label": "Raw"}, {"column": 2, "label": "Interpreted"}]
    }]
  }]
}
```

Chart indices are **zero-based positions in this dataset's columns**, never names.
The example assumes sequence/raw/interpreted in positions 0/1/2; inspect your actual
descriptors before selecting. Duplicate names are legal. For plottable results,
include at least one suitable chart. Use sequence as the primary axis for source
order/equal-time comparisons; retain source times and origins in the results.
Label the clock/sequence and known units; do not infer units or synchronization.
Each series has a visible numeric marker and label. All observations are separate
points; chart values and SVG attributes map them to dataset, row and columns.
Coordinates are approximate; exact values remain in labels, table and evidence.
Null, nonnumeric and nonfinite selected coordinates are omitted with an actual
observation count. Lists, blobs, decimal strings, nonfinite strings and repeated
rows remain unchanged. No sampling, interpolation or deduplication occurs.

Every dataset must retain SQL, its original execution request and absolute library,
positive `max_rows`/`max_bytes`, exit code zero, outcome and successful version 1
response. Ordered columns require CLI `name`, `logical_type`, `encoding`; rows are
arrays. Preserve `run_id`, `snapshot_id`, `complete`, and actual `{kind, limit}`
for limited results. Keep different query snapshots in separate datasets. For
aggregates, explicitly list **every contributing source and field** in context;
the writer cannot infer omitted contributors from projected rows.

`complete`, `empty` and `limited` are accepted; failed/cancelled/timed-out inputs
are refused. Empty results show No data. Limited results prominently state the
actual limit and partial scope. Findings must accurately describe those outcomes.

## Limits and retry

The writer allows 10,000 total rows and 16,777,216 final UTF-8 bytes, including
tables and embedded evidence. Parsing is also bounded at 64 MiB. Oversized inputs
fail with explicit narrowing guidance; nothing is silently truncated or split.
No CLI limit changes or automatic queries accompany rendering.

Files use exclusive nonfinal temporary output, flush/close, and atomic no-clobber
hard-link publication. A destination without hard-link support fails; choose a
supported filesystem. Name collision retries are bounded. Previous files and
input evidence are never replaced. On failure, retry the retained JSON after
correcting the output location or input; **do not rerun SQL automatically**.
Handled failures remove temporary files where possible; cleanup errors identify
the remaining `.tmp` path. Process interruption may leave a nonfinal `.tmp`, but
never a partial completed HTML. This is not a power-loss durability guarantee.

Reports contain escaped text, inline CSS/SVG, native tables/details and inert JSON
in `pre#report-evidence`, protected by restrictive CSP. No script, network assets,
sidecars or runtime libraries are needed. Move/open the completed file yourself.
Unknown uncertainty, source age and snapshot age remain separate facts.


## Explicit history reruns

A successful `run_history.py rerun --id ID` envelope is also accepted unchanged:
`request.command=history`, `request.action=rerun`, `source_history_id` and the
retained `history_inspection` identify the original execution. The helper captures
its exact SQL and actual limits before the explicit rerun. The new response has a
new run identity and current-input snapshot. Keep this command identity; do not
relabel it as a direct query. History search/get and save retry are never datasets.
A failed rerun cannot borrow old rows. Prior history contains no archived result
rows. Report rendering reads captured evidence only, even with the library absent.

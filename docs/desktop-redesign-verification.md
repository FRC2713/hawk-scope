# Desktop simplification verification

Date: 2026-11-11. Windows x64 development verification. This records the desktop redesign; it does not mark broader Story 2.1 human acceptance or clean-host packaging complete. Linux/macOS verification remains deferred to release preparation.

## Change boundary

Catalog and SQL are fixed views; fields remain with their session; import and inline robot creation share one nonmodal window. One SQL buffer preserves edited text and the previous completed result. The UI uses default egui/eframe 0.37 components and egui_extras 0.37 tables. Native clipboard integration is explicitly enabled because eframe default features are disabled.

Shared core/CLI source and existing library data were not changed. Tests and native imports use disposable libraries. The pre-redesign dirty-tree desktop/Cargo/README snapshot is in `target/desktop-before-redesign/`, with its scoped diff in `target/desktop-redesign.diff`; this is development evidence, not a committed baseline.

## Automated checks

- `cargo test --locked --no-default-features`: passed all 12 public integration tests (6 catalog, 2 CLI, 4 process). The private Q5/practice decoder oracle remained explicitly ignored and was not rerun for this UI-only change.
- `cargo test --locked --features desktop --lib`: all 16 tests passed after clipboard, bounded catalog selector sizing, and result-scroll corrections, including repeated frames with a long robot name and deferred one-shot result-scroll reset.
- `cargo build --locked --features desktop`: passed. Final executable SHA-256 `12B63C298E3C4DD31DDC2EE40DAE377999BB56BCA316EFF7BA0FACE4B6881650`.
- `cargo fmt --all -- --check`: passed.
- `cargo tree --locked --no-default-features -e normal`: passed; no eframe, egui, egui_extras, or rfd in the CLI dependency tree.

Regression coverage includes exact source-bound field SQL; discovery filtering without SQL changes; dirty replacement and export baseline behavior; preserving pending intake; committed-source session resolution; refresh/mutation races; prior-result provenance after errors/cancellation/timeouts; zero-row columns; distinct null/string/array/binary representations; clipped previews with exact full values; invalid robot form retention; indeterminate outcomes without blind retry; and SQL shortcut focus/modal isolation.

## Independent review

The parent agent inspected code and exercised the Windows app while the implementation agent ran checks. This adapts BMAD's independent review to the user's explicit two-worker arrangement. It is not claimed as a context-free reviewer run. The UX worker separately reconciled the implementation contract and current BMAD spines.

Findings corrected during review: generated session SQL newline escapes, duplicate-name identity labels, focus-gated Ctrl+Enter, modal Escape/focus return, explicit hidden/missing session selection, zero-row result headers, initial snapshot staleness, first-load filtered selection, redundant single-source field columns, missing-glyph overflow labels, growing catalog-pane width, disabled native clipboard support, and inherited scroll position for new results.

## Native Windows checks

Parent-operated inspection, first build SHA-256 `1C03A5D85E71FC31FB68075A9AD858B5AF48BDC0800B3924276C88A7B7AB6504`, using disposable data:

- Empty catalog and native Q5 fixture picker.
- Create robot (`ux`, season 2026) from the import selector.
- Successful 63-observation import, with Open session unavailable until refreshed source resolution.
- Correct Qualification 5 / MAREA session, six session-scoped fields.
- Inline `/Drive/Velocity` inspection; Use in SQL creates an explicit source predicate and focuses the editor.
- Ctrl+Enter produces 20 rows; selected-cell inspection preserves `0.6000000000000001` exactly.
- Untouched generated SQL closes without a discard confirmation; shutdown completes.

Computer Use was initially interrupted by the user. It resumed only after the user's explicit request on 2026-11-11. The following checks passed on build SHA-256 `986F27E67FF413B9AB6FC2121781D10E806C3C7256A052D60736E7F8367E1BD2`, using `target/desktop-redesign-native/library` and synthetic fixtures:

- Stable catalog pane width across navigation and repaints; readable More menus.
- Native paste into SQL; exact-value Copy followed by Ctrl+V returns `9007199254740993` without precision loss. Empty string, null, empty list, text `NULL`, and base64 binary remain visibly distinct.
- Invalid SQL reports failure while retaining the previous result under Previous result. A successful zero-row query retains its column name and type.
- A 20,000-row query returns 10,000 rows with an explicit result-limit notice. An expensive query shows Running and Cancel, then Query cancelled while retaining the previous output and its truncation notice.
- Catalog navigation leaves edited SQL intact. Use in SQL prompts before replacement; Escape cancels and restores trigger focus. Confirmed replacement produces editable source-bound SQL and focuses its editor.
- Search with no matches clears the selected session and presents a distinct empty state. Clearing filters restores the list without silently selecting a substitute.
- Native resizing from a 1160 x 800 client area to 800 x 560, editor/result splitter adjustment, and result-table scrolling remain usable.
- Fresh import defaults to the newest-created robot. Importing Q5 under a different robot reports the existing owner and no added/reassigned data; retrying under the owner reports Already imported — no data added.
- Invalid WPILog reports Import failed. Hiding and reopening its nonmodal window preserves file, robot, and error.
- At 800 x 560, create `UX final` / 2026 inside the import selector, import Q6 (63 observations), wait for catalog refresh, open Qualification 6 / MAREA, inspect `/Drive/Velocity`, generate SQL, and execute with Ctrl+Enter (20 rows).
- Untouched generated SQL closes without a discard prompt; the app exits cleanly.

CLI readback after this pass confirmed two sources total: the original Q5 and newly imported Q6. Duplicate and invalid import attempts added no sources.

This pass found one further issue: a new result inherited the previous table's scroll position. The final build resets horizontal and vertical offsets once when a successful result next renders, preserving column widths and ordinary navigation state. Failed queries and cancellation retain the previous result's scroll position. Cell inspection keeps separate scroll state per run/cell. All 16 desktop tests, formatting, and the Windows build passed after this correction.

The final build was launched for its targeted native recheck, but Computer Use reported a physical Escape interruption before its state was observed. Automation stopped immediately. Native verification of this last scroll correction remains pending; the passed cases above refer to the preceding build. The implementation plan remains in review, separate from the user's authorization to commit the work.

Timeout, indeterminate import outcomes, and hiding an actively running import remain covered by automated state/process checks rather than this native run. No screen-reader, all-scaling, clean-host packaging, or broader human Story 2.1 acceptance claim is made.

## Catalog tree refinement

The subsequent user request replaces the left Robot selector/session table with robot/season branches and session leaves. Search and Refresh occupy one compact row. Field and result tables use plain labels with native table selection instead of embedded selectable buttons. Explicit import reveal expands the correct branch without hiding other robots; ordinary branch collapse and navigation preserve the inspector and SQL.

Windows build SHA-256: `69103F607557909F4968A82DCFA48492F8410F2418923C677EBABF1BAA5145B4`.

- `cargo test --locked --features desktop --lib`: all 20 tests passed with normal parallel execution. New interaction tests cover independent robot identities, search/empty states, explicit reveal, collapse across navigation/refresh, pointer/Enter selection, and exact clipboard output. The long-name render regression checks pane bounds and header placement at 800 x 560. Existing result-scroll and outcome tests also passed.
- Formatting, Windows build, and diff whitespace checks passed. Core/CLI/dependencies did not change; their previously passed suite was not repeated for this presentation-only refinement.
- Parent diff inspection and a context-free BMAD quick review found no remaining issues. The review made no native-accessibility claim.

Computer Use was not resumed. The new tree/flat-cell appearance and native interaction checks remain pending, as does the earlier final scroll-fix native recheck. Automated egui frame interaction/render checks are distinct from native Windows verification.

## Story 2.1 resume native recheck

On 2026-11-11, after the user explicitly resumed Story 2.1, the parent agent completed the previously pending catalog-tree and result-scroll native recheck through Windows Computer Use. This supersedes those two pending agent-operated checks above; it does not replace the story's explicit human acceptance requirement.

Executable SHA-256: `69103F607557909F4968A82DCFA48492F8410F2418923C677EBABF1BAA5145B4`, copied from `target/debug/hawk-scope.exe` to `target/story-2-1-native-resume/hawk-scope.exe` to avoid interference with packaging builds. Library: the existing disposable `target/desktop-redesign-native/library`, containing synthetic Q5/Q6 sources. No new sources were imported in this targeted pass.

- The native robot/season tree displayed all three robot identities. Expanding `ux / 2026` exposed Qualification 5 / MAREA independently of the Qualification 6 session under `UX final / 2026`.
- Selecting Q5 updated its inspector and six field bindings. Clicking the plain `/Drive/Velocity` table row opened inline field details.
- Use in SQL produced editable source-bound SQL. Ctrl+Enter returned the expected 20 observations with the source timestamp and velocity columns.
- Scrolling to the final result row then running the same SQL again reset the new result to its first row (`1000000`, `0.0`). This verifies the previously pending result-scroll correction on the actual native build.
- Selecting the fourth velocity cell opened exact-value inspection showing `0.6000000000000001`.
- Returning to Catalog preserved the selected session and field. Collapsing its robot branch preserved the adjacent session/field inspector.
- Alt+F4 closed the application without a discard prompt for untouched generated SQL. A subsequent window inventory confirmed the verification executable had exited.

No clean-host, power-loss, broader scaling/accessibility, or human-operated acceptance is claimed by this targeted native recheck.

Human acceptance, 2026-11-11: when asked whether they had personally completed import, field browsing, SQL execution, and close/reopen in the current Windows app, the user answered **"Yes, it passed."** This supplies the story's human desktop-journey acceptance separately from the agent-operated checks above. It does not assert an independent clean-host packaging test or power-loss test.

## Packaged build follow-up

The resume corrections produced desktop executable SHA-256 `29ff33745be7bcc1cf436e3d13dc841ecbda0e3b876d48392d48bbc3b0986dcf`. Its relocated CLI imported the real Q5, reopened the MAREA match-5 session, discovered all 606 field bindings, queried 1,228,819 observations and verified retained-original bytes using the conventional packaged runtime. Evidence: `target/story-2-1-packaged-q5/verification.json`.

The agent launched this package against that disposable real-Q5 library for an additional native check, but the first Computer Use call reported a physical Escape interruption before any window state was observed. UI automation stopped immediately. No additional packaged-desktop interaction or shutdown pass is claimed. The earlier user-confirmed human acceptance and completed catalog-tree/scroll recheck remain the recorded native evidence.

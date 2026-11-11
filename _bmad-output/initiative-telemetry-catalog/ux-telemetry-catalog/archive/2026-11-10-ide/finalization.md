> Historical and superseded on 2026-11-11. See [archive notice](README.md). This file does not define the current UI or current verification status.

# UX finalization - 2026-11-10

The accepted offline-release UX is finalized in DESIGN.md and EXPERIENCE.md. Eleven reviewed HTML references were promoted to mockups; working copies remain as process history. No user-supplied imports required reconciliation.

## Resolved review findings

- R17 correction/preview: accepted offline CLI/agent candidate generation, local HTML before/after review and explicit stale-checked apply; desktop remains status/warnings only.
- Recovery: accepted save/conflict retention, cancellation/previous-result labels, chart repair, mapping conflicts/removal, import partial success and loading/folder failure behavior.
- Setup/history/headless reuse: eight named journeys with source requirement IDs; history entry is outside Analysis.
- References: corrected catalog shortcut to a new draft, removed import-time practice-name/tag controls, normalized accepted-behavior annotations and promoted links.
- Upstream reconciliation: R8/R10/R13/R14/R17 refined; R25-R30 added and UX adopted as companions. Architecture preserves stable IDs and adds AD-11/AD-12.
- Required R23-R24 follow-on UX remains separate; it is not an offline first-release blocker.

## Checks performed

Required distillation/extraction covered all eleven mocks, canonical decisions and initiative. Twenty component names are paired across visual/behavioral tables. Token references, requirement IDs, document paths and HTML navigation links resolve. Promoted HTML has no scripts or network assets. Structure and dependent prose passes completed; findings applied in editorial-review.md. Architecture lint and independent update gate passed.

No browser/native rendering, runtime feature behavior or cross-platform implementation was verified in this handoff. Earlier opaque token contrast calculations do not verify native focus/chart states.

## Nonblocking implementation obligations

The literal visual tokens and inherited widget treatments are provisional starting values, not individually approved color/font specifications. Revisit during native UI implementation and verify scaling, overflow, contrast, focus, keyboard and chart alternatives on Windows/Linux/macOS. Keep the accepted composition/behavior.

Choose exact CLI/API shapes, confidence thresholds, duplicate detection, safe file-publication handling, query naming, restoration/splitter details and storage breakdown before their owning stories depend on them. Architecture separately gates storage adoption, shared query/mutation contracts, platform matrix and operational policies. AdvantageScope remains a candidate convenience, not required integration.

The proposal contains 28 offline stories and two required follow-on epics. It is not the active production ticket tree; approve the split before epic inception/refinement. The historical GPUI spike and its status were left unchanged. No code, benchmarks or implementation tests were run as part of this documentation handoff. No commit was possible because the workspace is not a Git repository.

## Subsequent epic inception

2026-11-10: User approved the split/order. Six active epic envelopes now exist (IDs 2-7); refinement precedes executable story creation. Historical GPUI spike moved to standalone backlog preserving built/review status. No builds started.

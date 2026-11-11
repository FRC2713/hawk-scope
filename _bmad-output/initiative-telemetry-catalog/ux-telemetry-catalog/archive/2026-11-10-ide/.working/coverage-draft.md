> Historical and superseded on 2026-11-11. See [archive notice](../README.md). This file does not define the current UI or current verification status.

# Current draft coverage

Both UX spines remain draft. All twelve behavior proposals were accepted; the latest five mockups illustrate those decisions and await visual feedback.

Eleven offline HTML references cover catalog/session details, import grouping, saved query/chart setup, new query, fields/mappings, knowledge inspection, execution history, alignment preview, robot creation, import results, and representative recovery states. All are linked inline from the spines and listed in the review index. Local links resolve; no scripts or network assets are used. Rendering and native behavior are not verified.

Eight named journeys cover import/setup, local analysis, external agent analysis, renamed fields, knowledge inspection, CLI alignment preview/apply, historical execution reuse, and headless ingestion/later-conversation reuse. CLI-only invocation and apply steps remain written flows. The alignment report is a visible local browser artifact, not a desktop alignment editor.

Recovery references illustrate failed save, conflicting saved analysis, incompatible chart, mapping conflict, read failure and cancelled query with previous results labeled. One example is expanded by default. Other ordinary empty/loading/focus variations reuse the written state rules and inherited controls; they are not separate screen designs.

The previous coverage/consistency review is a historical snapshot. Its first-release alignment and recovery gaps now have accepted behavior and visual references. Follow-on R23-R24 still require separately scoped UX design. Accepted saved analysis, practice metadata, chart interactions and desktop knowledge visibility need upstream requirements reconciliation at handoff.

Remaining finalization: visual feedback on new references, extraction/promotion of keepers, editorial polish, explicit triage of provisional tokens/native verification, and final status. Existing render-draft.py is obsolete and must not overwrite the revised references.

# UX update finalization - 2026-11-11

The user authorized replacing the implemented IDE shell and updating its BMAD design contracts. [DESIGN.md](DESIGN.md) and [EXPERIENCE.md](EXPERIENCE.md) now describe a compact egui Catalog/SQL tool. Final status records settled design direction; it does not assert implementation, native acceptance or packaging completion.

## Reconciled decisions

- Fixed Catalog/SQL views and one temporary SQL buffer replace explorer sections, Analysis draft lists and named temporary tabs.
- Session/field inspection is adjacent to session discovery. IDs, paths, bindings and provenance are disclosed on demand; explicit Use in SQL prepares editable SQL with no hidden filters.
- Single-file import is nonmodal. Robot creation belongs inside its selector and commits independently; cancelling import does not delete the created robot. Submitted file/robot and actual terminal outcome remain authoritative.
- Only loss of unexported user-authored SQL and interruption of active work require confirmation. Untouched generated SQL needs no discard ceremony.
- Exact result values, types/encodings and honest previous-result, clipping, limit and cancellation states remain required.
- [Deferred scope](deferred-scope.md) retains later domain requirements without imposing their former screen placement. Windows is the development verification target; Linux/macOS checks belong to release preparation.

The active initiative, Story 2.1, owning epic envelopes, delivery plan and architecture references now point at this scope. Historical requirement changes remain in append-only memlogs. No core/CLI/data rule was relaxed.

## Input reconciliation

All eleven promoted HTML mocks, working references/generator, earlier spines, review reports and handoff were inspected and moved or copied into the [superseded archive](archive/2026-11-10-ide/README.md). Each archived design/report has a historical notice; links were adjusted for its new location. The archive preserves previous decisions, including future-workflow intent and obsolete REVLOG examples, without remaining a current contract. GPUI research and library data were not touched.

The seven IA surfaces are spine-only in this headless update: Catalog, session inspector, field browser/inspector, SQL, import, library details and external CLI. Creative tools are off; new HTML mocks would repeat standard widgets without establishing native behavior.

## Document checks and review

The document author checked required section order, frontmatter, token references, paired component names, requirement/journey coverage, applicable states, local links and superseded-reference discoverability. [Editorial review](editorial-review.md) records the structure/prose pass and parent cross-review. Mechanical results are recorded there after execution.

Parent cross-review found two useful implementation checks: preserve columns for successful zero-row queries; allow initial first-session selection but clear an inspector when later filtering/removal hides its selection. These are explicit in EXPERIENCE.md and handed to the implementation owner.

No optional multi-lens reviewer dispatch or new user-input reconciliation was needed. No new product decision remains open in this update.

## Evidence limits

This is document verification. The implementation owner and parent own Rust tests and native Windows evidence in the [desktop implementation plan](../plan-simplify-desktop.md). Neither archived approval statements nor this finalization establish screen-reader conformance, human usability acceptance, clean-host packaging or Linux/macOS verification. Future capabilities need presentation refinement in their owning stories.

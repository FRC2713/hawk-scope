# Cloud follow-on rubric and requirements reconciliation

Reviewed 2026-11-09. Verdict: pass for initiative-level architecture; no critical or high findings. No production implementation or runtime validation was performed.

## Rubric

- AD-8 now makes shared cloud data and browser-link analysis sharing required follow-on capabilities. It preserves R1–R22 as the offline first release and does not silently add hosted query compute to that release.
- Initial shared-data queries run on analyst machines. Hosted interactive-analysis execution is explicitly a separate concern. This matches the user's correction of the original cloud-server wording.
- AD-10 captures reading, interaction, copying and extension, with explanatory context. It inherits common interpretation/query semantics rather than allowing each notebook to invent robot identities, mapping or alignment rules.
- The core/presentation boundary and all original robot, source-retention, synchronization, query-snapshot and agent-knowledge decisions remain intact. The speculative basic-app/notebook split has not silently removed R10, R11 or R13.
- DuckLake/S3-compatible storage and marimo remain candidates. No provider, notebook product, native embedding mechanism or shared catalog implementation is adopted.
- Deferred decisions are gated before their dependent implementations: catalog authority/publication/concurrency and workload before R23; context/provenance/copy/retention/rerun rules and notebook integration before R24. Authentication, access, hosting, runtime isolation and operations are covered. These are appropriate downstream contracts at initiative altitude.
- Stable AD identifiers are preserved, with the new handoff decision added as AD-10. Every AD has Binds, Prevents and Rule.

## Requirements reconciliation

| Requirements | Coverage |
| --- | --- |
| R1–R3, R15–R16 | AD-1–AD-3, AD-6 preserve import, catalog, robot identity and recording grouping |
| R4, R7–R8, R17, R22 | AD-2, AD-4–AD-6 retain query interpretation, rename-only identity, alignment and sample-driven views |
| R5–R6, R12 | AD-1, AD-7 preserve headless CLI and external agent workflows |
| R9–R11, R13, R18 | Capability map and structural seed retain naming, egui direction, basic desktop/charts and three-platform delivery |
| R14, R19 | AD-7 retains searchable history and persistent scoped knowledge |
| R20–R21 | AD-3, AD-6, AD-8 retain originals and offline/concurrent snapshot behavior |
| R23 | AD-8 and cloud integration gates cover shared cloud data, analyst-local queries and offline inputs |
| R24 | AD-10 and shared-analysis gates cover browser links, context, interaction, copy and extension |

## Memlog and prototype reconciliation

The nine most recent memlog entries confirm the progression from broadly stated cloud-server operation to analyst-local execution, contextual browser-link handoff, and follow-on delivery. AD-8 and AD-10 reflect those refinements. No approved direction is lost. The narrower basic-app/richer-notebook split and marimo embedding remain exploration, as recorded; neither is promoted into a release dependency. README identifies the existing GPUI/SQLite executable as a synthetic feasibility experiment, matching the spine's structural seed and leaving the adopted egui direction intact.

## Minor editorial observation

Low: follow-on acceptance is stated under the initiative's Boundaries heading, while Done when contains only first-release checks. The meaning is explicit and internally coherent, so this does not block finalization. Moving the phase-completion sentence into Done when would make acceptance easier to locate.

## Limits

This is a scope/coherence and rubric review. Current technology behavior and embedding feasibility belong to the separate research/reality-check reviews. Exact analyst scale, data budgets, shared catalog topology and reproducibility guarantees are intentionally unresolved implementation gates, not claims of readiness to build those features independently.

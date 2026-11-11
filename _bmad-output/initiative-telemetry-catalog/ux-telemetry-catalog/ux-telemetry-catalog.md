---
title: Hawk Scope UX
status: final
updated: 2026-11-11
scope: Story 2.1 desktop simplification
---

# Hawk Scope UX handoff

[DESIGN.md](DESIGN.md) defines direct egui composition and inherited visuals. [EXPERIENCE.md](EXPERIENCE.md) defines Catalog, a single SQL buffer, contextual field inspection and nonmodal single-file import. This is the approved 2026-11-11 replacement for the IDE shell. Final means the UX contract is settled; it is not a runtime or story-acceptance claim.

[Deferred scope](deferred-scope.md) retains later import, mapping, alignment, chart, saved-analysis, history, knowledge and sharing requirements. Their earlier navigation choices do not constrain this implementation.

## Reference and verification status

All current surfaces are specified by the two spines and ordinary egui components. Creative tools are disabled for this headless update; no new HTML reskin is an implementation reference. The native Windows implementation is verified separately. [Finalization](finalization.md) records document checks and evidence limits.

All eleven old mocks, working drafts/generator, prior spines and old reviews are in the [superseded archive](archive/2026-11-10-ide/README.md). It retains history without competing with current instructions.

## Delivery references

- [Story 2.1](../tickets/epic-local-catalog/tickets/story-import-one-wpilog-through-desktop-and-cli.md): current requirements and native acceptance obligations.
- [Initiative](../initiative-telemetry-catalog.md): product requirements across delivery increments.
- [Architecture](../architecture-telemetry-catalog/architecture-telemetry-catalog.md): unchanged core/data/query rules and scoped presentation boundary.
- [Delivery plan](../delivery-plan/implementation-plan.md): owning stories and deferred capabilities.

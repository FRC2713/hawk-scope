---
title: "Use egui for Hawk Scope"
status: accepted
date: 2026-11-06
---

# Use egui for Hawk Scope

## Context

Hawk Scope needs a desktop telemetry catalog, SQL workbench, and interactive time-series charts alongside its headless CLI. The [GPUI experiment](../gpui-feasibility-results.md) demonstrated working Windows controls and charts, including actual GPUI Kit components. It also required application-owned viewport navigation and telemetry-specific plotting composition. The [framework research](../research-gpui-desktop-framework/research-gpui-desktop-framework.md) and subsequent comparison identified egui_plot's existing navigation and linked-plot capabilities as a closer fit.

The user approved keeping egui for now after reviewing these tradeoffs. This is a fit and implementation-effort decision, not a measured performance ranking. No equivalent new egui prototype or comparative benchmark has been run; Linux/macOS prototype execution remains unverified.

## Decision

Use egui/eframe for the desktop and egui_plot for charts for the current iteration. Keep telemetry services and CLI independent of GUI types. Establish a deliberate visual and interaction design rather than inheriting the prior project's appearance. Preserve the GPUI research and prototype evidence for reference.

This records the implementation direction; the existing executable is still the GPUI experiment. Dependency selection, replacing that experiment, and target-platform verification remain implementation work. Revisit the choice only if concrete product or platform needs warrant it.

## Options considered

- **egui/eframe with egui_plot — selected:** Documented numeric plotting, zoom/pan/reset, and linked axes/cursors reduce the chart interaction work expected for this product.
- **GPUI with GPUI Kit — not selected for this iteration:** Viable in the Windows experiment, but its component benefits did not justify the extra telemetry plotting and navigation work for Hawk Scope.

## Consequences

- UI layout, typography, styling, and workflows need explicit design effort; this choice does not automatically resolve the old project's appearance.
- Gaps, recording boundaries, clock offsets, large-data handling, and query correctness remain application responsibilities.
- The current GPUI UI must be replaced or isolated when production desktop implementation starts; retain reusable framework-independent fixture/query logic where appropriate.
- Pin a compatible egui ecosystem dependency set and verify Windows, Linux, and macOS builds and launches. This decision does not waive the initiative's platform requirements.
- Experimental GPUI JavaScript panels are not part of the chosen stack. Any later agent-authored visualization mechanism needs a separate design.

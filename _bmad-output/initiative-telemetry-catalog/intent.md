# User intent — 2026-11-05

## Product goal

Build the next iteration of the bigdata project. Read ../bigdata as background without biasing too closely toward it. Organize telemetry saved as .hoot, revlog, and primarily wpilog by match or practice session, grouped by robot name. Provide a catalog for viewing matches. Support direct SQL queries and, more importantly, generic questions through an AI agent using skills for Claude Code and Codex, including questions about individual matches and robots.

## Schema

Track schema evolution because the same name can change throughout the season. Group schemas by robot instead of globally.

## Changes and continuity

Rename the product. Evaluate GPUI instead of egui. Improve the UI substantially. Remove or refactor in-app agent chat to allow Claude Code/Codex and drop the OpenRouter part. Most other ideas remain close to the previous project, including the CLI and skills, Parquet layout, disk layout, and input processing.

## Clarifications — 2026-11-05

- A session can contain multiple logs, usually one WPILog and many Hoot/REV logs. WPILog must not be required.
- Users create robots and select a robot when importing, defaulting to the newest robot.
- One practice WPILog represents one practice session. How Hoot/REV logs establish or join practice sessions remains uncertain.
- No backward compatibility or migration is required; bigdata never really shipped.
- Schema evolution is only column renaming. Changes of meaning, unit, or type should be new columns; supporting more complex evolution is out of scope.
- Charts and query history would be nice. Agent-created arbitrary visualizations are an exploratory idea, potentially through JavaScript-defined UI. The user identifies GPUI chart and JavaScript UI capabilities as leads to evaluate, not verified dependencies.
- Delivery is local desktop plus CLI, ideally in one binary.

## Approved Hoot grouping — 2026-11-05

The user approved automatic grouping from preserved native Hoot run folders under the selected robot, with no WPILog requirement. Preserve source folder provenance. Use match metadata to associate recordings with matches while retaining separate run identity. Keep replay recordings separate. For older or flattened files, suggest groups from filename and timestamp evidence; use manual create/attach when evidence is ambiguous. A run is not necessarily one enable/disable cycle. Cross-format clock alignment and REV grouping remain undecided. Validate the inference with real multi-bus captures before release; the review had only synthetic local fixtures.

## Approved REV grouping and format — 2026-11-05

Support only REVLOG format version 2; unsupported versions receive a clear version error. The user approved association by robot/event/match metadata while preserving individual recordings, one practice session per file when match metadata is absent, suggested attachment to existing WPILog/Hoot sessions using timestamps and available metadata, and manual create/attach when ambiguous. Do not group files solely because they share a directory. This settles REV grouping; precise cross-format clock alignment remains open.

## Approved synchronization — 2026-11-05

Use the proposed offset-only model for the first iteration: session_time_us = source_time_us + offset_us. Prefer recorded clock anchors, including Hoot RobotTimestamp pairs when present. The user approved multiple shared state transitions, shared-telemetry correlation, and manual matching-event/offset adjustment as fallbacks. Preserve raw timestamps and expose alignment method and uncertainty; preview overlays for manual alignment. Prefer WPILog as the reference when present, otherwise another recording. Do not equate independent file-start zeroing or session membership with synchronization. Defer drift correction. Validate staggered starts, repeated enable cycles, and reboot boundaries; forward-fill requires established continuity. Numerical accuracy thresholds remain to be validated on paired recordings.

RobotTimestamp clarification: CTRE records Timer.getTimestamp() in seconds paired with Phoenix time. WPILib defaults that value to FPGA time, matching standard same-boot roboRIO WPILog's clock after conversion to microseconds; overridden/replay clocks need separate handling. Evidence: https://api.ctr-electronics.com/phoenix6/stable/java/src-html/com/ctre/phoenix6/HootAutoReplay.html and https://github.wpilib.org/allwpilib/docs/release/java/edu/wpi/first/wpilibj/Timer.html.

## Approved first-release scope — 2026-11-05

- Product name: Hawk Scope.
- Allow cross builds from the start for Windows, Linux, and macOS. Exact architectures and build-host/toolchain strategy remain implementation decisions to evaluate early.
- Use external Claude Code and Codex for now; no first-release in-app agent chat or OpenRouter integration.
- Include basic charts and query history in the first-release UI. Simple or provisional presentation is acceptable; advanced polish and chart interactions can follow.

## Approved desktop framework — 2026-11-06

After the GPUI prototype, Kit chart tests, and comparison, the user decided: "okay lets keep egui for now". Use egui/eframe with egui_plot for this iteration, prioritizing existing telemetry chart interactions and less application-owned plotting work. Redesign the UI deliberately. Preserve the GPUI findings; the framework decision does not claim a performance advantage or completed cross-platform verification.

## Approved agent-first analysis replan - 2026-11-14

Defer Epic 4 native chart editor and saved SQL/chart workspace, preserving their requirements. Epic 5 depends on the necessary verified Epic 3 query contracts, not Epic 4 completion. Prioritize skills for both Claude Code and Codex to discover local telemetry, inspect schemas, execute queries and answer with source context.

Add agent-generated, self-contained HTML reports containing embedded data/assets, explanations, charts, executed SQL, creation time and robot/session context. Reports are ordinary user-managed files in a consistent output folder, opened in the browser. New runs create new files; opening never reruns queries. No report database, report browser UI, embedded webview, notebook runtime or cloud sync in this increment.

Move searchable execution history to Epic 5, preserving execution identity, outcomes, context and explicit rerun semantics. Preserve existing desktop SQL, cancellation, previous-result labels and failure/conflict protections; safety is not deferred with the workspace. Reusable sourced knowledge follows the first working agent-query/report path. Cloud data access and browser sharing remain required follow-on Epics 6 and 7. This supersedes earlier first-release native-chart/workspace scope and serial 3 -> 4 -> 5 order; it does not cancel deferred requirements or weaken query/mutation safety.

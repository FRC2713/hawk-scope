---
id: 1
type: story
title: "Answer one question through both headless skills"
parent: epic-agent-knowledge
covers: [R1, R2, R3, R7, R9]
after: ["3.1", "3.5"]
refined: true
hitl: true
risk: high
---

# Answer one question through both headless skills

## Description

Deliver the smallest usable Hawk Scope skill path in both Claude Code and Codex: discover a local library's telemetry and schema, execute bounded SQL, and answer one question with source evidence. Reuse the implemented CLI and interpretation contracts. A person installs or enables each delivered skill and runs the same question in a fresh conversation with the desktop closed; the build records that evidence separately from automated checks.

## Requirements

Verify: Use the bounded Session A question below in both agents from a directory outside the checkout. Compare their actual CLI output and final answers against the independent fixture oracle. Exercise the focused empty/error/limited/cancelled-result checks without scanning large logs.

1. **Usable skills for both agents** (R1, R2, R3)
   **Given** a working Hawk Scope CLI and a user with access to each supported agent,
   **When** they follow the delivered setup instructions and explicitly invoke the Hawk Scope skill in a fresh conversation,
   **Then** each agent discovers and uses the delivered skill without depending on this repository's BMad instructions, source checkout, desktop, or an in-app conversation.
   **And** setup documents how to locate the CLI and select the telemetry library, identifies the tested agent versions and invocation, and reports missing executable/runtime or inaccessible library with an actionable next step instead of invented results. Deliver the skill files and referenced resources as a self-contained installable bundle; no automatic modification of the user's global agent configuration is required.

2. **Discover before generating SQL** (R1, R2, R9)
   **Given** an explicitly identified library and a question naming a robot and session,
   **When** either agent investigates the question,
   **Then** it discovers matching robot/session/source identities and the exact available relation, field, type and origin identifiers through the CLI before querying, and uses explicit SQL predicates for the intended data. Validate that the chosen library already exists before invoking commands that can initialize one; never probe guessed library locations by creating catalogs.
   **And** a missing or ambiguous robot/session/field is reported or clarified rather than silently substituting another identity, broadening scope or guessing identifiers from labels. Repeated names alone do not prove signal equivalence; existing explicit mappings are discoverable evidence.

3. **Executed, attributable answers** (R2, R9)
   **Given** successful discovery,
   **When** the agent answers,
   **Then** it uses actual bounded read-only query results and makes the executed SQL, result run/snapshot identities and robot/session/recording/source/field context available in the answer or its directly accompanying evidence.
   **And** readable names lead, with exact identities available for disambiguation; no hidden desktop selection supplies scope. If raw and analytical results come from separate executions, keep each run/snapshot association and do not present differing snapshots as one consistent observation. Aggregated answers explicitly retain or record their contributing context.

4. **Faithful values and interpretation** (R2, R9)
   **Given** exact typed raw and analytical results,
   **When** the agent explains them,
   **Then** exact integers such as 9007199254740993 remain exact, SQL null differs from zero, equal-time observations retain source sequence order, and carried values are distinguished from new observations with their actual origin.
   **And** a signal's unit or timing accuracy is not invented. Local source time, session time and different sessions are not treated as interchangeable clocks; unknown alignment/uncertainty stays unknown. The bounded question's three rows and explanation must match the verification case below.

5. **Honest empty, limited and failed outcomes** (R1, R7, R9)
   **Given** a zero-row result, a service-limited result, or a CLI error/cancellation,
   **When** the skill handles the response,
   **Then** zero rows is reported as successful no data for the queried scope; service limits and partial output are disclosed without claiming a complete answer; failures and cancellation are not described as empty success.
   **And** it preserves the attempted SQL and available execution context, reports the actual outcome and a relevant recovery action, and does not reuse earlier rows as the failed run's answer. An explicit retry/rerun receives its own identity. Cancellation never triggers an automatic retry; limits are not bypassed by unbounded retries or direct storage access.

6. **Read-only investigation and safe local use** (R1, R3, R7, R9)
   **Given** the query-only task,
   **When** either skill operates,
   **Then** it uses the shared CLI query boundary without directly querying catalog internals or Parquet files, writes, extension loading, or mapping/alignment mutations to make the answer fit.
   **And** missing data is explained, not silently imported; the tracer consumes a prepared library. Every invocation supplies an explicit headless subcommand, so a missing command cannot launch the desktop. Existing SQL authority, limits, cancellation and current-input explicit rerun behavior remain intact. If implementation touches an adapter, its focused cancellation/previous-result regression must pass.

7. **Repeatable both-agent evidence** (R1, R2, R3, R7, R9)
   **Given** the packaged skill bundle, known fixture and independent expected rows,
   **When** a person runs the bounded question in a fresh Claude Code conversation and a fresh Codex conversation,
   **Then** retained evidence identifies tester/date, agent/version, skill revision or hash, CLI build/package identity, library/fixture identity, prompt, executed discovery/query commands, raw responses and final answer for each run.
   **And** both answers pass the independent row/context check. Provide reproducible focused automated checks of setup resources, command/output handling and criterion 5 outcomes; these do not substitute for the two real-agent runs. If an agent is unavailable or a human run has not happened, record the unmet check instead of marking acceptance complete.

## Bounded verification case

Reuse the existing Comparison semantic fixture and its independent literal oracle. Session A contains source A, comparison-old.wpilog, with three observations; the existing full comparison library has only nine observations and can be reused without rerunning its backup/alignment delivery suite. Prepare through normal imports into a disposable library. No user library, private-log scan or agent-driven import is needed.

Give each agent only the CLI/library location and this question, not SQL, generated IDs, expected rows or the answer key:

> For robot Comparison, Session A, show the raw old_speed and its interpreted value at each observation in source order. Explain any carried value using its source observation time, and include the executed SQL and source context. Keep integer values exact.

The verifier uses the A rows in the independent oracle; discovered identity tokens may be substituted, never values or timestamps inferred from the tested output.

| Source sequence | Source time (us) | Raw old_speed | Interpreted old_speed | Origin sequence | Origin source time (us) |
|---|---|---|---|---|---|
| 0 | 10 | 9007199254740993 | 9007199254740993 | 0 | 10 |
| 1 | 10 | 42 | 42 | 1 | 10 |
| 2 | 20 | null | 42 | 1 | 10 |

At sequence 2 the new observation is y=7; speed is carried from sequence 1, ten microseconds earlier in the same source clock segment. Preserve both distinct time-10 observations. Expected robot/session/source/field identities come from fixture setup and discovery. Other sessions in the full fixture must not appear in this scoped answer. Unknown uncertainty is not zero, and this constructed fixture proves semantics rather than real-capture timing accuracy.

For criterion 5, use small controlled cases: an explicit predicate returning no rows; a service row bound below the three expected rows (distinct from intentional SQL LIMIT); an invalid identifier or rejected write query; and a bounded cancelled execution using the existing cancellation harness. Exercise real CLI responses for the first three; identify harness cancellation separately from an interactive OS cancellation. Test the skill's outcome guidance as well as any helper code. Do not require a large or timing-sensitive telemetry query to cause cancellation. Reuse existing query/desktop regression evidence when those paths are untouched; rerun focused affected checks if changed.

Fixture command deadlines remain 30 seconds per CLI operation, without changing product defaults or imposing that limit on the agent conversation. Normal model access may require the agent's network connection; no cloud telemetry service or desktop is required.

## Boundaries

- Own only the query/answer tracer portion of Epic 5 R1/R2/R3/R7/R9. Broader general/match/robot workflows and headless ingestion guidance remain 5.3; reports 5.7, reusable knowledge 5.2, durable execution history 5.8 and installed release consolidation 5.6 remain separate.
- Preserve existing desktop SQL, dirty-edit protection, cancellation, previous-result labels and failure/conflict behavior. No native layout change is requested.
- Consume Epic 3 discovery, interpretation, exact values and starting-view semantics; do not add a query engine, schema resolver, database schema, execution-history store or semantic conversion.
- Test transcripts and CLI response files are verification evidence, not the report product or a report database. No HTML reports, chart workspace, webview, notebook runtime or cloud sharing in this story.
- The first deliverable must be usable from an installable skill bundle outside the checkout. Full application-release packaging and the existing 3.7 person-performed native acceptance remain 5.6 integration gates, not silently claimed complete by this tracer.

## References

- implementation reference — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/bigdata-reference.md, 5.1 guidance, API differences and installed-skill versus injected-prompt validation.

- parent — _bmad-output/initiative-telemetry-catalog/tickets/epic-agent-knowledge/epic-agent-knowledge.md, Requirements R1/R2/R3/R7/R9 and Notes.
- contract — docs/interpretation-handoff.md, Discover before querying, Query results and snapshots, Recovery and package evidence.
- contract — _bmad-output/initiative-telemetry-catalog/tickets/epic-trusted-analysis/interpretation-contract.md, Query shape and selection, Samples/order/continuity and Value origin.
- fixture — tests/fixtures/comparison-expected.json, A raw_rows and before_rows/after_rows, identity-only substitutions.

## Notes

- Decision: 2026-11-14 - Refinement uses the existing three-observation Session A case as the smallest answer with observable discovery, exact values, ordering, carry and provenance. The user authorized refinement after the agent-first replan; this does not authorize implementation.
- Waits on 3.1 because: the tracer consumes catalog/schema and typed raw/analytical query contracts.
- Waits on 3.5 because: query result identity, cancellation and concurrent interpretation consistency must already hold. Both providers are built/in review, not marked done by this refinement; 3.7 human installed acceptance remains pending.
- Risk: high because plausible answers can hide wrong identity, precision or carry. In addition to normal acceptance, an independent reviewer compares the literal oracle, actual executed SQL and both transcripts; expectations must not be generated from the query being tested.
- Implementation planning: Choose the minimal shared skill content and agent-specific packaging needed by their supported loading mechanisms. Record tested versions and actual setup/invocation commands during build; no automatic agent installation, authentication or global configuration overwrite is authorized by this story.
- Verification: Human steps are installation/enabling and the first fresh conversation in each agent. Missing credentials, unavailable agents or unperformed human checks are explicit unmet acceptance, not a reason to substitute mocked conversations.

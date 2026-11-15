# Bigdata reference guidance for Epic 5

User-approved guidance, 2026-11-15. Read this when planning any Epic 5 story; open only the bigdata sources relevant to that story. These are implementation references, not inherited requirements. The Epic 5 ticket, Hawk Scope query handoff and approved agent-first scope take precedence. This guidance does not expand story scope, change dependencies or authorize implementation.

Reviewed sibling checkout: `../bigdata`, HEAD `3ce7965`; its working tree had an unrelated `src/app.rs` modification. The review inspected source and recorded experiment evidence; it did not rerun bigdata tests or live-agent trials. Paths below are relative to the Hawk Scope repository root. If the sibling checkout is unavailable, use this guidance and Hawk Scope's contracts; do not substitute guessed old APIs or make bigdata a runtime dependency.

## Where each story should look

| Story | Useful reference | Apply to Hawk Scope |
|---|---|---|
| 5.1 Both-agent query tracer | Skill generator, discovery workflow and small agent evaluation case | Maintain shared analytical guidance with only necessary agent-specific setup; discover actual identifiers, query through the CLI and return source-backed answers. Keep the existing three-row fixture and real installed-skill checks. |
| 5.7 HTML reports | Ordinary-file evidence in the analysis-knowledge prototype and real-data trial | Capture executed SQL, data, source context and explanations; create a new artifact and keep opening separate from execution. The prototype is not an HTML reporting implementation: build the approved self-contained HTML file, not its multi-file runner or registry. |
| 5.2 Sourced knowledge | Fresh-agent reuse trial and prototype descriptions/context | Preserve source, applicability, assumptions and limits; help an agent adapt reasoning without applying another robot's facts. Avoid a fixed catalog of parameterized SQL templates or a custom analysis language. Knowledge stays in Hawk Scope's catalog under the epic's rules. |
| 5.8 Execution history | Trial's fragmented query-history evidence | Preserve individual execution identity, outcomes and context with explicit reuse. The trial motivates useful context, not a new analysis-group entity, report database or guaranteed historical snapshot. |
| 5.3 Broader both-agent workflows | TelemetryBench tasks, hidden variants, recovery and unanswerable cases | Grow a small bounded question set; compare actual executed queries and answers against independent expected results. Separate correct recovery from a flawless first attempt. |
| 5.4 Knowledge viewer | Prototype's read-without-execution behavior and scoped explanations | Make source, applicability and inferred/confirmed status inspectable; retain the approved read-only standard-egui scope. The prototype supplies no native UI design to copy. |
| 5.5 Cleanup | Generated-content freshness checks | If content is generated, keep its authored source and packaged output synchronized; do not introduce a generation framework solely for cleanup. |
| 5.6 Installed delivery | Both-engine evaluation and runtime setup documentation | Check complete portable bundles and actual skill loading in fresh conversations. Keep agent/version/build/fixture evidence and outstanding human/platform acceptance explicit. |

## Patterns worth reusing

- **One maintained source of analytical guidance.** Bigdata's `generate_skill_files` composes authored CLI guidance and domain knowledge into `SKILL.md`, `sql-recipes.md` and `setup-and-maintenance.md`; `skill_files_are_fresh` checks generated output. Use a similarly small shared source or equivalent packaging arrangement for both agents. A new Rust generator or public generate-skill command is not required by this reference.
- **Discover, execute, explain.** Robot-scoped discovery, exact returned view/field identifiers, checking `ok` before results, explicit collection selection and actual SQL execution are useful foundations. Favor relevant bounded discovery over dumping every robot and field. A combined context command is a possible later convenience, not a prerequisite or added 5.1 deliverable.
- **Independent evaluation.** TelemetryBench isolates the library, withholds expected answers/SQL, retains attempted commands and responses, and replays queries against known data. Borrow only the machinery needed for the current story. Preserve exact numbers, nulls, duplicate multiplicity and row ordering where meaningful; a nonempty explanation alone does not prove that its claims are correct.
- **Ordinary, inspectable evidence.** The prototype captures SQL, context, results and explanatory limitations without changing captured files on later edits. Its check-run operation reads rather than re-executes. Apply that distinction to report opening and explicit history reruns using Hawk Scope's own contracts.

## Contracts and instructions not to copy unchanged

1. **CLI and output.** Bigdata's `--json`, `--data-dir`, view names, string-valued rows, 500-row cap and `total_rows`/`truncated` contract are not Hawk Scope's API. Use the current versioned envelope, logical types/encodings, `complete`/`limit_reason`, run/snapshot identity and supported limits from `docs/interpretation-handoff.md`. Do not paginate separate executions as if they were one guaranteed snapshot or invent total counts.
2. **Time and identity.** Recipes partitioning only by match or ordering only by timestamp are insufficient for Hawk Scope's robot/session/source/continuity model. Preserve source order for equal-time events and reset boundaries, actual value origins and unknown alignment. Team number is not robot identity. A field-name resemblance, shared session or presumed logging convention is not compatibility evidence.
3. **Rigid skill rules.** Do not inherit blanket prohibitions on help/version checks or SQL files, assumptions that the binary is already on PATH, or unconditional execute-immediately instructions covering mutations. Hawk Scope supports SQL files, which can avoid shell-quoting mistakes. Resolve the actual executable/runtime and chosen existing library; always invoke an explicit headless subcommand.
4. **Installation and ingestion scope.** Bigdata's automatic first-use installation and ingest-first workflow do not authorize those actions in 5.1. That story consumes a prepared library and delivers setup instructions/installable skills; broader ingestion guidance and final release packaging have their own owners.
5. **Prototype architecture.** The knowledge runner recognizes a small fixed set of analyses and uses its own context/file checks. Do not port its substitution language, direct Parquet inspection or file hashing as a replacement for the shared CLI/query snapshot. Its manifests are not a requirement for report registration or a new database. No native workspace, notebook runtime, webview or cloud service is introduced.

## Evidence and limits that matter

The fresh-agent Q64 trial successfully adapted prior analysis to real telemetry and preserved source evidence. It also exposed friction: an observed team number did not identify the stored robot, expected source sequence values were absent, and the agent needed repeated compatibility probes. The runner was too tied to synthetic assumptions; the agent ultimately maintained its adaptation and evidence as ordinary files. This supports source inspection and reusable explanations before more analysis infrastructure. It was one task with one agent and no control run; it does not establish general reliability or time savings. Its raw timestamp fallback must not override Hawk Scope's current ordering contract.

Bigdata's benchmark supports both Codex and Claude, but its prompt builder embeds the skill text directly into the prompt. That can test query behavior without proving that an installed skill is discovered, loaded, or able to resolve its companion files. Keep these checks distinct:

- deterministic CLI/result and oracle checks;
- real-agent query/answer behavior with retained evidence;
- actual installed-skill loading and use in each agent outside the source checkout.

Story 5.1 still requires the latter two in fresh conversations. Do not replace them with injected prompt text, mocked conversations, reference-query validation, or old bigdata scores. Use small fixtures and targeted runs; the full paid benchmark is not a new delivery gate.

## Source map

- `../bigdata/skills/bigdata/SKILL.md` — generated discovery/query workflow and companion-file organization; old API details require translation.
- `../bigdata/src/prompts/skill_cli.md` and `../bigdata/src/prompts/analysis_knowledge.md` — authored CLI/domain guidance and recipes; inspect semantics before reuse.
- `../bigdata/src/cli.rs` — `generate_skill_files`, `cmd_generate_skill`, and `skill_files_are_fresh`; canonical content and packaging freshness pattern.
- `../bigdata/skills/bigdata/setup-and-maintenance.md`, `../bigdata/.claude-plugin/plugin.json` and `../bigdata/README.md` — historical installation/plugin packaging; not proof of current Hawk Scope installation or Codex support.
- `../bigdata/bench/README.md`, `../bigdata/skills/bigdata/evals/evals.json` and `../bigdata/src/benchmark/agent.rs` — isolated tasks, expected results, both-engine execution, trace/replay and injected skill prompt. Keep answer keys outside agent workspaces.
- `../bigdata/prototypes/analysis-knowledge/README.md` — disposable ordinary-file reuse experiment and its explicit consistency/authoring limitations.
- `../bigdata/_bmad-output/initiative-massive-simplification/experiment-agent-knowledge-reuse.md` — fresh-agent real-data results, independent oracle and observed friction.
- `docs/interpretation-handoff.md` and this epic's `epic-agent-knowledge.md` — authoritative current contracts and scope when any reference disagrees.

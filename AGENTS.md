# Code Guidelines

Prefer performant idiomatic Rust that is easy to read and maintain.

When building UI elements, prefer using pre-existing elements instead of trying to invent new ones by joining others that don't necessarily belong.

This project has not shipped to anyone, there is no currently active user. Do not retain anything for 'legacy' or backward compatibility reasons. Instead, remove this sort of thing during refactors for cleaner code, easier maintenance, better performance.

## Testing

Prefer small fixtures and focused tests, especially for data analysis and log files. Run affected checks during development; complete required broader checks after review fixes settle.

Reuse successful test evidence from the current work, including subagent runs, when the relevant code, dependencies, features and environment are unchanged. Record the exact command, tested source state, executed test count and result. A summary without supporting output, or a zero-match run, is not passing evidence.

After a fix, rerun checks affected by the changed behavior and its callers. Repeat broader suites only when shared behavior changed, evidence is stale, or coverage is uncertain; state the reason. Do not weaken assertions or omit required acceptance checks to save time.

Use one build/test coordinator per shared Cargo target directory. Avoid overlapping Cargo invocations and rebuilding executables still in use. Use bounded test parallelism for independent fixtures; run timing-sensitive cancellation tests alone.

# UI Writing

Use short, familiar labels that name the user's action or data: "Import logs", "New session", "Session name", "Remove from import". Use sentence case and consistent names across screens.

Put the action beside the item it affects. Show progress where the user is looking, with actual counts when available and a clear phase when the total is unknown. Never invent a percentage.

Keep IDs, ownership rules, decoder details, and storage terminology in details unless the user needs them to make a choice. Error messages should say what happened and what the user can do next. Avoid redundant instructions, stock reassurance, marketing language, and invented labels such as "ready groups" or "session destination".

When generating UI text with Astra or another model, specify the audience, action, and length, give a concrete example, then review the rendered text in context. Prefer direct wording over a growing list of banned words. Guidance: [OpenAI writing style](https://developers.openai.com/api/docs/guides/latest-model?model=gpt-6-astra), [Microsoft UI writing](https://learn.microsoft.com/en-us/windows/apps/design/style/writing-style), [progress indicators](https://www.nngroup.com/articles/progress-indicators/).

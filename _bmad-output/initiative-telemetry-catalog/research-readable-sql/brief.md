# Readable SQL research

Approved 2026-11-16. Snapshot: Hawk Scope fe88d3051a5c08b8caa78f644bb951acd94815a6 (fe88d30), master; comparison bigdata 3ce7965860a0c76f2dc6695cac8f6d4fa1b23de9.

1. How do raw views, analytical views, mappings, and signal aliases work and how are they tested?
2. Where are desktop SQL, CLI discovery, agent guidance and query history produced or consumed?
3. Why do these surfaces have their current shape, and what did their introducing changes deliver?
4. What do Epic 3, the delivery plan and catalog diagnostics plan promise, and which promises have actionable tickets?
5. How does bigdata expose SQL names, identity and mappings?
6. What native DuckDB facilities support views, metadata predicates and compatibility, and what costs do they imply?

Budgets: 15 files per analysis question, 10 commits per history question; normal validation. Code researchers exclude _bmad-output/, _bmad/, .agents/ and other planning folders. Planning researcher has an explicit exception for question 4. External documentation and proposed designs remain separate from code evidence. User explicitly requests recommendations and SQL examples, overriding the skill's factual-only report convention. No production edits or production tests required. Agent briefs omit the motivating design request. Report target: research-readable-sql.md.

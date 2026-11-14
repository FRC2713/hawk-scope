# Research brief: telemetry import throughput

Decision: choose an implementation plan that makes exact telemetry imports fast and scales across repeated logs. The user authorizes code/history research, online research, Bigdata comparison and subagents; production implementation is not requested in this turn.

Questions:
1. How are observations prepared, buffered, published, queried and regenerated? What tests protect exactness and lifecycle behavior?
2. Why were sparse rows, per-source fields and per-field appenders introduced? Which rationale is recorded versus inferred?
3. How does Bigdata convert, persist and register telemetry, and what correctness/performance evidence exists?
4. What do official DuckDB/DuckLake sources recommend for bulk append, Arrow/data chunks, Parquet registration, schema evolution and file sizing? Which APIs exist in the pinned local runtime?
5. Which bounded experiments distinguish write batching from schema growth, and what implementation/acceptance plan follows?

Baseline: Hawk Scope 8a4ddb339bc245472c6b4cdbca168a54604a19ce, branch master; Bigdata 58ac589bd06a2be6ab4bd89e05123b45209f7443. Current Hawk working-tree additions are explicitly included as a separately labelled supplement because this request follows the current implementation. No user changes will be discarded or committed. Historical facts use committed sources; current measurements record build/source identities.

Budgets: up to 15 code files and 10 history results per code analyzer; normal validation; three parallel researchers. Code researchers exclude _bmad/, _bmad-output/, plans and specifications as factual code evidence. Executed benchmark reports in Bigdata docs are allowed, with reported measurements distinguished from reruns. Web researcher receives no project context and uses primary sources only. Parent performs API feasibility checks and small isolated experiments if needed, then writes the implementation plan separately from factual code research.

Prior research titles in reach: telemetry storage; GPUI desktop framework. This is a new focused import-throughput investigation, not a reproduction of general storage selection.

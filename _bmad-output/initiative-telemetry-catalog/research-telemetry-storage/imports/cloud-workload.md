# Cloud selection inputs, November 19, 2026

The approved product scenario has one designated uploader per team library, multiple readers, disconnected event analysis, retry-safe imports and consistent units. Cloud concurrency, recovery targets and the monthly budget remain unspecified. The 10 GiB library is a target scenario.

The [external reader delivery contract](../../../initiative-telemetry-catalog/tickets/epic-trusted-analysis/external-ducklake-contract.md) requires a fresh ordinary DuckDB client to query durable definitions without an application process. Its acceptance cases include an external transaction held across imports and mapping edits. This is a requirement input.

The [Q72 benchmark record](../../../../docs/readable-sql-handoff.md#session-query-cost-as-the-library-grows) reports one paired run per layout, four threads and a 2 GB memory limit. The Q72 preview took 104.40 s on the 289 MiB native copy and 85.04 s on DuckLake. The aggregate took 91.74 and 125.18 s respectively with equivalent counts and correlation. The separate release CLI observations query processed 11.6 million observations in about four seconds in the recorded user session. No cloud service, 10 GiB latency or concurrent-reader capacity was measured.

---
title: 'Telemetry storage: file formats and table management'
type: technical
topic: telemetry-storage
decision: Select a cloud-primary and offline telemetry architecture with one designated uploader
source: native-web-research
status: complete
claims_verified: 2
claims_unverified: 19
preset: standard
validation: normal
created: 2026-11-08
updated: 2026-11-19
---

# Telemetry storage: file formats and table management

## Executive summary

**For HawkScope as specified, keep DuckLake locally and use DuckLake behind the cloud query API. Start with one cloud importer and one query service.** The deciding factor is a local feature: engineers can attach an ordinary DuckDB client to the live library and keep reading while the desktop imports. Native DuckDB is the simpler target if the product explicitly accepts immutable exports or queries through an owning process instead. ClickHouse Cloud becomes a contender if representative concurrent queries exceed the DuckDB service's latency or cost target. One uploader makes the upload protocol simpler in all three designs. [6][31][32][33]

### Cloud selection, November 19

All three candidates can offer offline queries and avoid a local server for ordinary desktop use. The following scores are engineering judgments on a 1–5 scale. Cloud performance scores reflect available deployment options and remain provisional until measured. Hard product requirements take precedence over the weighted total. The original local-only study follows below.

| Deployment | Cloud concurrency and performance 35% | Operations and sync 30% | SQL compatibility 20% | Cost and migration 15% | Weighted / 5 |
|---|---|---|---|---|---:|
| DuckLake locally and in cloud | 4 · independent cloud readers | 3 · catalog, files, backups and retention | 5 · shared DuckDB definitions | 4 · reuses published layout | 3.90 |
| Native DuckDB locally and in cloud | 3 · one owner shares CPU, memory and disk | 5 · simplest service if one owner suffices | 5 · shared DuckDB definitions | 3 · local access and recovery changes | 4.00 |
| Native DuckDB locally, ClickHouse Cloud | 5 · managed scale and isolation options | 2 · two engines, publication and parity | 2 · saved SQL and alignment need validation | 2 · managed compute plus engineering | 3.05 |

Native leads on preferences and fails the current independent **live** local reader requirement with ordinary direct file attachment. The ClickHouse candidate shares that laptop limitation. If direct reads of a published event snapshot are enough, native DuckDB becomes the first choice. A local query broker also permits concurrent clients but changes the external access contract. No option requires a cloud-shared writable database file mounted by laptops. [6][31][32][33]

**Choose each end independently.** The live-reader constraint selects the laptop layout only. One uploader makes **DuckLake on the laptop plus native DuckDB in the cloud** the strongest additional pilot: a single service could own a durable volume and serialize publishing while serving cloud readers. This removes the hosted lake catalog and its file lifecycle, at the cost of implementing a second persistence path, validating shared views against both layouts, and operating single-owner backup and failover. Among the three requested choices, DuckLake throughout reuses the current publisher and permits independent cloud readers. Keep that as the starting design. Prefer the hybrid if its measured operating savings and recovery behavior justify the second storage path. Cloud ClickHouse could likewise be paired with the existing DuckLake laptop. [6][31][32][33]

**Deployment.** Keep the local SQLite-backed DuckLake and published views. In cloud, use a transactional catalog (PostgreSQL for independently deployed workers), object storage for data, and DuckDB for SQL. Put authentication and query resource limits at the service. Start with a single serialized publisher for imports and metadata edits. Operate additional query workers when reader demand warrants them. Test backup and restore of the catalog together with every referenced object. Retain files required by active readers when compacting or expiring snapshots. A single uploader simplifies write coordination while query isolation, long readers, recovery and safe cleanup remain operating costs. [3][4][31]

**What crosses the network.** Before an event, a laptop downloads a complete, versioned event package including source identities, readings, mappings, units and alignment revisions. Verify it before switching the local event to that version. At the field, the designated laptop imports and analyzes new originals immediately and records a pending upload. On reconnect it sends each original under a team-scoped content hash plus a stable import request ID and its robot/session assignment. Keep upload authorization on the service. A single publisher serializes requests, checks the receipt, and commits telemetry membership, interpretation revision and the completed receipt together before acknowledging. If the acknowledgment disappears, retrying returns the same receipt. An existing object alone means only that the bytes arrived. Reject reuse of a request ID with changed bytes or assignment. If a replacement uploader submits a new ID for the same original and assignment, return the existing membership. Require an explicit operation for reassignment. The team can replace a lost uploader by revoking its upload authority before assigning another. [3][31][34]

**Corrections and recovery.** Let readers use their pinned interpretation offline. For v1, publish unit and alignment corrections in cloud through the same publisher. Keep pending originals and local memberships in a separate local queue across refresh. Replace only the downloaded revision and reconcile the queue against acknowledged memberships. Distinguish an import from a correction so replaying an upload never restores old units. Keep original logs separately from query storage, plus a recoverable catalog of manual mappings, assignments and revisions. Originals alone cannot reconstruct user decisions.

**Cost and exit.** For native, budget the owner host, durable disk, snapshots, restore time and the standby needed for the availability target. For DuckLake, add a catalog, its backups, object requests, retained historical files and query-worker hours. For ClickHouse Cloud, price the selected tier's compute, storage, backups and transfer, plus maintaining one analytical contract across two engines. All three incur original retention and offline download traffic. Compare an event weekend and an idle month at the same region, concurrency and restore target. No usage trace or budget supports a monthly total yet. Keep immutable inputs, revisioned interpretation metadata and exact result fixtures as the exit path. [32][33][35]

**What could overturn the selection.** First verify the local external-reader requirement with the team. Then run optimized, equivalent queries against a 10+ GiB representative season on equal cloud resources. Push session filtering into the telemetry scan before alignment. Use the 20-row preview, the full Q72 correlation and a season aggregate. Run one importer with 1, 4 and 16 concurrent readers as test points. Record p50/p95, scanned rows/bytes, spill, peak memory, import duration and cost per event. These concurrency levels are experiments, not usage forecasts. Include direct reader held across a write, loss of acknowledgment after commit, a correction made while a laptop is offline, and restoring onto a fresh host. Use an explicit stable ordering or a full aggregate for correctness checks. The unordered preview can return different valid samples. Compare counts, nulls, tie behavior and signal origins before ranking speed. Agree on a p95 and monthly budget before the test. Prototype ClickHouse if the optimized DuckDB deployment misses them, and select it only if the measured improvement pays for SQL compatibility and operations.

For indicative pricing, the [native service digest](digests/cloud-native.md), [DuckLake digest](digests/cloud-lake.md) and [ClickHouse digest](digests/cloud-click.md) show the dated prices, assumptions and excluded costs. Their example bills cover different resources and cannot establish which deployment costs least.

The existing local A/B already reproduced the slow Q72 preview on both layouts, 104.40 seconds native and 85.04 seconds DuckLake. Only one trial per layout ran on a 289 MiB native copy. These measurements identify an expensive view and cannot rank cloud capacity. [36]

### Earlier local-only selection, November 8

**Keep Parquet as the leading durable physical format, but do not yet commit to a custom SQLite manifest. Pilot DuckLake with a SQLite catalog against that simpler-looking baseline.** DuckLake is the preferred candidate if its offline packaging, build burden and failure tests pass: current documentation explicitly supports multiple local processes, data/catalog snapshot isolation and multi-change transactions. That addresses this application's actual correctness problem better than merely choosing a columnar file. This is a conditional research recommendation, not an adopted architecture. [1][2][3]

The runner-up is **immutable Parquet + a purpose-built SQLite catalog + private DuckDB query instances**. It has fewer table-layer components but requires a publication protocol, immutable metadata revisions, reader protection and garbage collection. The strongest argument against DuckLake is that those application concerns do not disappear: its cleanup guidance still relies on retention exceeding active query lifetime, and cross-process orphan cleanup deserves explicit testing. [4][5]

DuckDB native storage is credible for a single owning process or immutable per-recording files, but direct concurrent read/write access to one native database by independent GUI/CLI processes is not its in-process model. Iceberg and Delta are real alternatives, not alternative physical encodings; their current integrations add catalog or transaction-boundary work that is difficult to justify without external interoperability needs. [6][7][8]

**ClickHouse remains a conditional analytical alternative:** server mode adds a managed local service and Windows WSL; clickhouse-local owns one data directory per instance; chDB Rust is experimental with Linux/macOS targets listed. None automatically supplies the complete application metadata snapshot. [23][24][25][26]

**Evidence limits:** no benchmark, build, packaging or crash test ran. Most implementation claims are medium-confidence, primary-source-only and **unverified independently**. Scores below express engineering judgment. Dataset sizes/rates are unknown. Verification distinguishes multiple pages from independent publishers; a stable documentation banner is not an operational proof.

## Requirements and candidate screen

The caller supplied these hard gates: local/offline Windows/Linux/macOS; simultaneous GUI and agent CLI; crash-recoverable import; one snapshot captured at query start, including file membership, schema/robot identity and clock mappings; raw types/timestamps retained; no mandatory external service. Scale is deliberately unspecified. Preferences weight correctness/custom code reduction 35%, deployment/build simplicity 25%, analytical fit 20%, exit portability 10%, maturity 10%.

| Candidate | Screen and role |
|---|---|
| Parquet + SQLite custom catalog + DuckDB | Finalist A; smallest table-layer dependency surface, custom lifecycle responsibility. [1][5] |
| Parquet + DuckLake SQLite catalog + DuckDB | Finalist B; preferred pilot, conditional on platform/failure tests. [2][3][4] |
| Immutable DuckDB files + SQLite catalog | Finalist C; credible wildcard that avoids shared native writes; retains custom lifecycle and engine-format coupling. [6][9] |
| Arrow IPC/Feather V2 + SQLite catalog | Finalist D/control: preserves Arrow types and supports LZ4/ZSTD; evidence does not establish a superior durable telemetry query path. [10] |
| Parquet + Delta/delta-rs | Finalist E, conditional; native Rust path exists, but cited transaction scope is one table and local atomic commit primitives must hold. [8][11] |
| Parquet + Iceberg | Deferred: DuckDB direct-table access is read-only; writes use a REST catalog. A Rust implementation exists, so a daemon is not intrinsic to the format, but an embedded catalog/writer integration is unproven here. [7][12] |
| ORC | Screened out for this stack: current DuckDB community reader documents projection pushdown and post-scan filters. No evidenced advantage offsets another integration. This is not a claim that ORC itself is unsuitable for analytics. [13] |
| ClickHouse server / local / chDB | Explicitly screened below: analytical contender; server adds lifecycle/Windows WSL and cross-table transaction concerns, embedded Rust path remains experimental. [23][24][25][26] |
| SQLite-only telemetry | Retain as a tiny-corpus control, not declared too slow. SQLite's local transaction model fits; bulk sparse analytical performance is unmeasured. [5] |

ClickHouse server, clickhouse-local and chDB were added explicitly by the user and are evaluated below. A managed local service is a tradeoff to assess, not an automatic rejection merely because the earlier proposal was daemon-free. Other dedicated server time-series databases add a service outside the initial scope. Other files or embedded engines can be reconsidered if the proposed pilot fails; an exhaustive catalog would not improve this decision.

## Selection matrix and sensitivity

Scores 1–5, higher better; **judgment, not benchmark results**. Unproven hard gates remain conditions, not silently passed. Each cell inherits the source qualification of its rationale.

| Stack | Correctness 35% | Deploy/build 25% | Query fit 20% | Exit 10% | Maturity 10% | Weighted /5 |
|---|---:|---:|---:|---:|---:|---:|
| B DuckLake/SQLite/Parquet | 4 [2–4] | 3 [16][17] | 4 [1][3] | 4 [1][3] | 3 [18] | **3.65** |
| A custom SQLite/Parquet | 2 [5] | 4 [16] | 4 [1] | 5 [14] | 4 [5][14] | **3.40** |
| C immutable DuckDB shards | 2 [6] | 4 [16] | 4 [6] | 2 [9] | 4 [9] | **3.10** |
| E Delta/delta-rs/Parquet | 3 [8] | 2 [11] | 4 [11] | 4 [11][14] | 3 [8] | **3.00** |
| D IPC + custom SQLite | 2 [5][10] | 3 [10][19] | 3 [10] | 4 [10] | 4 [10] | **2.85** |

A versus B is close. B gains two correctness points by owning table transactions; it loses one simplicity and one maturity point. If build/deployment gets 45% and correctness 15% (other weights unchanged), A wins 3.80 versus B 3.45. If DuckLake still requires essentially the same custom correctness protocol, lowering its correctness score from 4 to 3 gives 3.30 and A wins. The decision turns on demonstrable code removal and packaging cost, not a generic “lakehouses are better” claim. Independent evidence for that top-two implementation advantage is missing; validate it in the pilot.

## Physical representation and query fit

Parquet offers columnar groups, nested encoding, and direct DuckDB projection/filter pushdown with metadata-dependent skipping. Apache's format documentation and DuckDB's implementation documentation corroborate this general fit; neither establishes the fastest layout for these logs. Parquet is an open file format, **not a multi-file transaction/catalog mechanism**. [1][14]

Arrow IPC/Feather V2 is attractive for result exchange and caches: it stores Arrow data types directly with optional compression. That does not establish archive size, selective-scan advantage or a transaction layer. Native DuckDB keeps SQL storage inside the engine, but the 2.0 format cannot be read by older DuckDB releases; immutable shards would still require explicit catalog publication and retention. [9][10]

**Proposed experiments, not findings:** compare typed narrow tables `(recording_id, signal_id, raw_time, sequence, value)` grouped by compatible value family against wider coherent struct/sample groups. Keep an integer raw timestamp and clock-segment ID; apply versioned constant offsets at query time. Do not turn every signal into a file, every session into a giant global union, or every value into a string without measuring consequences. Stable robot-scoped IDs must remain separate from display names; a rename is a mapping revision, not a type conversion.

Sort/cluster candidates by recording, signal family and raw time; test per-recording versus bounded multi-recording files. Record row-group/file counts, bytes scanned and planning time. File/time statistics should prune before decoding where the selected engine supports it. Test both raw-time pushdown and alignment-transformed predicates: an expression that computes aligned time may need a translated raw-time bound. This is a query-planning hypothesis, not a promised optimizer behavior. [1]

Required query fixtures: loop-period tails across robots/events; current hotspots joined to match states; cycle-time extraction from pose/state transitions; complete-match segmentation with gaps, resets and uncertainty. Validate temporal join tolerances, missing-data semantics and tie-breaking separately from storage choice.

## Correctness and lifecycle burden

### A: custom SQLite manifest

SQLite WAL provides a stable read-transaction view and permits readers alongside one writer; it does not atomically commit external files. Long read transactions can hold back checkpoints. [5]

The following is a **proposed protocol requiring implementation tests**. Finish, validate and durably publish uniquely named immutable data files before one SQLite transaction exposes their manifest entries and matching schema/alignment revisions. Queries capture a catalog generation and exact file list, plus all query-affecting mappings, into an immutable query context. Never discover new files through a live directory glob mid-query. Publish deletion/reimport/compaction as a new generation; keep old files while any query or retained history references them. Define idempotency keys and detect interrupted imports. Reconcile unpublished orphans after crashes.

A SQLite read snapshot alone does not prevent the filesystem collector deleting a file. Protect capture-to-read and read-to-completion with a cross-process retention/pin protocol. Lease expiry must not delete files under a merely paused process. A conservative first version may reclaim only under exclusive maintenance when all query processes have released ownership. Exact platform durability ordering, recovery and backup must be tested, not assumed from “atomic rename.”

### B: DuckLake on SQLite

DuckLake documents snapshot isolation for data and catalog changes; a committed transaction containing data or DDL changes generally creates one snapshot; read-only transactions and transactions that only insert and then delete all their inserted rows create none. Keeping recordings, typed telemetry and query-affecting mapping/alignment tables inside the same DuckLake transaction is therefore the candidate way to obtain one visibility boundary. A separate application SQLite database does **not** become part of that guarantee merely because both are SQL. [3]

DuckLake supplies table operations and a file-deletion queue, reducing custom file-list/schema plumbing. But scheduled-file cleanup assumes no queries outlive retention; documented orphan cleanup excludes open writes in the same DuckDB instance, which is not evidence of protection for every other process. Coordinate maintenance, preserve snapshots referenced by history, and fault-test long readers plus another process importing/compacting. Avoid unrestricted cleanup in normal agent commands. [4]

Agent notes and search history are a separate workload. Proposal: keep independently editable notes/history in application SQLite, carrying scope, revision, author and referenced query snapshot. Only metadata that changes analytical interpretation must participate in the analytical snapshot. If notes themselves become query inputs, capture their revisions explicitly. Do not add private tables directly to DuckLake's internal metadata schema without a supported extension contract; ordinary DuckLake domain tables or a separate app database are clearer seams.

### Iceberg and Delta

Iceberg standardizes snapshots, manifests and field-ID schema evolution over immutable files. Those facilities are useful when several external engines must share tables; they do not automatically unify arbitrary application metadata. DuckDB's evidenced write path attaches a REST catalog. Native Rust Iceberg may support another approach, but this run did not establish a complete cross-platform embedded writer/catalog stack. [7][12][15]

Delta offers Rust operations and optimistic commits using storage atomic primitives; the retrieved delta-rs documentation limits transactions to one table. Current DuckDB Delta support includes creation/appends and platform-specific support, so “DuckDB only reads Delta” is outdated. Reimport/delete/schema features require testing the exact chosen writer/reader combination, and a manifest of table versions is still needed if one import spans tables and mappings. [8][11]

## ClickHouse: three different deployment choices

**ClickHouse is a credible analytical contender, but its three local modes solve different problems.** It does not displace the first two pilots under the present deployment/snapshot requirements; reconsider the server if the user accepts its local-service lifecycle and Windows runtime. This is a fit judgment, not a throughput verdict.

| Mode | What Rust integrates | Fit and remaining burden |
|---|---|---|
| ClickHouse server + MergeTree | Official Rust HTTP client; GUI and CLI address one server. [27] | Owns sorted parts, merging and concurrent table reads. Windows install guidance uses WSL; Linux/macOS run natively. A supervised local service can be offline, but must be packaged and managed. [23][28] |
| clickhouse-local | Spawn the CLI binary, or use it as a validation tool. | SQL over files without a server. Current defaults retain data; explicit `--tmp` is ephemeral. Docs recommend server for serving applications. Only one instance may use a given data directory at a time; simultaneous GUI/CLI use requires separate paths or one owning process. [24] |
| chDB | Experimental Rust FFI into native libchdb; stateful or stateless. | Rust crate lists Linux/macOS, not Windows. Default build downloads native library; vendoring is possible. It avoids a server but does not demonstrate independent-process shared-write safety or eliminate the manifest protocol over external files. [25] |

MergeTree stores sorted data parts with indexed granules, merges them in the background, and reads a query-time part set during concurrent inserts. Its documented TTL/old-part cleanup is engine lifecycle management. These capabilities justify testing it for high-rate telemetry if deployment becomes acceptable. They do not establish the required starting snapshot across several telemetry tables plus externally edited schema/alignment metadata. [28]

The transaction documentation distinguishes a single-block, single-partition insert from general transactions. Multi-statement commit/rollback remains experimental and requires Keeper/ZooKeeper, an Atomic database and non-replicated MergeTree tables; table creation must occur outside the transaction, and durability also depends on sync configuration. Therefore a server alone does not remove the app's publication/version coordination. Immutable import generations with an explicit visibility boundary are a potential design to test, not an evidenced turnkey guarantee. [26]

ASOF/non-equi joins, aggregation and window functions make ClickHouse relevant to irregular signal correlation, cycle extraction and segmentation. Test the same typed sparse versus coherent-wide layouts; do not presume every signal should be denormalized or that one engine must be faster. Query capability is evidenced, workload advantage is not. [29]

For a fair optional pilot, use a pinned prebuilt local server on Linux/macOS and a separately costed WSL installation on Windows, then run the exact four query fixtures and snapshot/crash tests. Measure service startup, idle resources, package size and upgrades as well as query time. A `clickhouse-local` or chDB scan over published Parquet is a cheaper engine comparison but leaves table management with SQLite. The official server Rust client avoids embedding the engine in every Rust compilation; that shifts cost to distribution, not to zero. [23][24][25][27]

Current evidence: the 26.10 announcement was published 2026-11-06; official packages list stable 26.10.3.7 and LTS 26.8.36.3. The chDB Rust crate 2.1.0 is a separate version line, published 2026-11-05 and explicitly experimental. A cached latest-page result initially gave 2.0.0; the fresh audit re-opened the source and corrected it. Do not confuse a wrapper version with its ClickHouse engine. ClickHouse engine license is Apache-2.0; Rust client is Apache-2.0/MIT. No project build or transitive-license audit ran. [25][27][30]

ClickHouse is not assigned a weighted total because native Windows packaging and the required metadata snapshot are unresolved gates in the evaluated combinations; a score would conceal that. It can win on future measured analytical needs if those gates are deliberately changed or met.

## Versions, installation, cost and portability

As retrieved, DuckDB 2.0.0 was released 2026-10-21; DuckLake 1.1's release announcement is dated the same day. Its stable documentation requires DuckDB 2.0. Current versioned Rust docs recommend `~1.20000.0`, and docs.rs exposes `1.20000.1`. A search result under `/current/` still advertised 1.5.6; this was corrected by opening `/2.0/`. DuckLake's FAQ/calendar retain stale future wording. Pin the tested engine/crate/extension combination; do not use nightly documentation to promise stable functionality. These versions have official corroboration, not independent operational verification. [9][16][18][20]

Bundled Rust DuckDB compiles native source; linking a supplied library avoids that compilation in consumers but shifts burden to binary distribution. Native Rust Arrow/Parquet is available. None of this establishes actual build duration. Test a minimal crate feature set and separate storage core from egui so CLI iteration does not rebuild UI dependencies. [16][19]

DuckDB caches extensions by version/platform and supports configured directories for offline packaging. Ship tested engine and extension artifacts for each supported target, with first launch tested without a network or prior user cache. SQLite integration warns about multiple SQLite copies in one process; audit both Rust dependencies and DuckDB extensions. The SQLite WAL documentation reports a fixed 2026 WAL-reset issue; require a patched runtime, including the SQLite inside extensions. [5][17][21]

License posture from retrieved upstream sources: DuckDB and DuckLake MIT; Arrow/Parquet Rust, Iceberg Rust and delta-rs Apache-2.0; SQLite public domain. No hosted subscription is required by the proposed local paths. This is not a transitive-license audit or legal opinion. Cost here is packaging, upgrades, tests and maintenance; no numeric engineering estimate is supported. [12][19][22]

Parquet lowers physical-data exit cost; DuckLake/Delta/Iceberg still require exporting a logical snapshot, not copying arbitrary physical files that may include deleted rows or old schemas. Retain original recordings and a versioned import manifest as the cheapest hedge. Proposal: expose `publish_import`, `capture_query_context`, `query` and `retire_generation` in the core, keeping table-layer internals behind that seam.

## Recommendation, contrary considerations and validation

Use this report in architecture planning as **two candidates awaiting evidence**, not a replacement architecture. Preferred pilot B has medium confidence from official transaction/concurrency docs; runner-up A wins if deployment/build burden or maintenance semantics erase B's correctness benefit. Strongest contrary consideration: append-mostly recording imports may need only a small custom manifest, while DuckLake adds extension/version management and still needs application-aware retention. No separate red-team pass ran.

| Validation | Decision evidence to collect |
|---|---|
| Minimal cross-platform packaging | Rust CLI + DuckDB + Parquet, then DuckLake/SQLite; clean/incremental wall time, peak build memory, binary/install size; cold offline launch. Agree acceptable budgets before judging. |
| Snapshot race | Query starts; other process changes mapping/offset and imports/reimports. Old query must retain complete old interpretation; new query gets complete new state. Include multiple telemetry tables and mid-query GUI refresh. |
| Crash/disk-full matrix | Kill before/after data flush, catalog commit, compaction publication; restart all processes. No visible partial import; recoverable orphans; idempotent retry. Power-loss durability requires an appropriate fault harness beyond process kill. |
| Retention and deletion | Long and paused readers, dead writer, orphan sweep from another process, snapshot-history rerun, disk pressure; no deletion of any live query file. |
| Actual workload/layout | Representative supplied recordings at measured sizes plus clearly synthetic stress multipliers. Four analysis fixtures above; correctness oracle, cold/warm latency, peak RAM, file count, bytes scanned, planning/import time. No invented production scale. |
| Semantics/portability | Nested structs, sparse nulls, timestamp precision/reset boundaries, rename/type conflict, robot identity, relocation and backup/restore; independent Parquet reader and logical export. |

Open questions: actual corpus distribution and retention duration; OS/CPU target list including Windows ARM64; acceptable clean build budget; SQLite versions in packaged extensions; chosen data layout; cross-process cleanup exclusion; notes/history search design; precise filesystem durability guarantees. These are the bounded spike's output. If B fails, use A only after its publication/retention tests pass. Refresh selection after two quarters, or sooner on engine/table-layer upgrades.

## Source appendix

Sources 1–30 were accessed November 8. Sources 31–36 were checked November 19. Undated sources are living documentation. M/U = medium confidence, independently unverified; H/V = corroborated claim scope only. Digests retain screening corrections and omitted leads.

| Ref | Supports | Publisher / source | Publication | Confidence |
|---|---|---|---|---|
| [1] | Parquet scan/write and pruning | [DuckDB Parquet](https://duckdb.org/docs/2.0/data/parquet/overview) | Undated | M/U implementation; H/V general format with [14] |
| [2] | SQLite local multi-process catalog | [DuckLake installation](https://ducklake.select/docs/stable/duckdb/installation) | Undated | M/U |
| [3] | Data/catalog snapshot transactions | [DuckLake transactions](https://ducklake.select/docs/stable/duckdb/advanced_features/transactions) | Undated | M/U |
| [4] | Reader-sensitive cleanup | [DuckLake cleanup](https://ducklake.select/docs/stable/duckdb/maintenance/cleanup_of_files) | Undated | M/U |
| [5] | WAL snapshots, writer/reader concurrency, durability, patched issue | [SQLite WAL](https://sqlite.org/wal.html) | Updated 2026-08-25 | H/V concurrency with [21]; rest M/U |
| [6] | Native DB ownership model | [DuckDB concurrency](https://www.duckdb.org/docs/2.0/connect/concurrency) | Undated | M/U |
| [7] | Iceberg direct read versus REST write | [DuckDB Iceberg](https://duckdb.org/docs/current/core_extensions/iceberg/overview) | Undated | M/U |
| [8] | Atomic primitives, single-table transactions | [delta-rs transactions](https://delta-io.github.io/delta-rs/latest/how-delta-lake-works/delta-lake-acid-transactions/) | Undated | M/U |
| [9] | Stable release and native-format break | [DuckDB 2.0 release](https://www.duckdb.org/2026/10/21/announcing-duckdb-200) | 2026-10-21 | M/U |
| [10] | Feather V2/IPC and compression | [Apache Arrow Feather](https://arrow.apache.org/docs/python/feather.html) | Undated | M/U |
| [11] | Current Delta features/platforms, Rust implementation | [DuckDB Delta](https://www.duckdb.org/docs/current/core_extensions/delta); [delta-rs](https://github.com/delta-io/delta-rs) | Undated | M/U |
| [12] | Rust Iceberg implementation/license | [Apache Iceberg Rust](https://github.com/apache/iceberg-rust) | Undated | M/U |
| [13] | ORC integration screen | [DuckDB community ORC](https://duckdb.org/community_extensions/extensions/orc) | Undated | M/U |
| [14] | Column groups/nested physical representation | [Apache Parquet concepts](https://parquet.apache.org/docs/concepts/); [nested encoding](https://parquet.apache.org/docs/file-format/nestedencoding/) | Undated | H/V general format with [1] |
| [15] | Table layer/snapshots/field IDs | [Apache Iceberg specification](https://iceberg.apache.org/spec/) | Undated | M/U |
| [16] | Rust binding/build/version | [DuckDB 2.0 Rust](https://duckdb.org/docs/2.0/clients/rust/overview) | Undated | M/U |
| [17] | Offline extension directories/version targeting | [DuckDB extension installation](https://duckdb.org/docs/2.0/extensions/installing_extensions) | Undated | M/U |
| [18] | DuckLake released 1.1/maturity | [DuckLake 1.1 announcement](https://ducklake.select/2026/10/21/ducklake-11/); [stable docs](https://ducklake.select/docs) | 2026-10-21 / undated | M/U |
| [19] | Native Rust format libraries/license | [Apache arrow-rs](https://github.com/apache/arrow-rs) | Undated | M/U |
| [20] | Published Rust crate | [docs.rs duckdb](https://docs.rs/duckdb/latest/duckdb/) | Undated | M/U; same author data |
| [21] | Independent SQLite concurrency check/link caveat | [DuckDB SQLite](https://duckdb.org/docs/2.0/core_extensions/sqlite) | Undated | H/V concurrency with [5]; rest M/U |
| [22] | Licenses | [DuckDB license](https://github.com/duckdb/duckdb/blob/main/LICENSE); [DuckLake FAQ](https://ducklake.select/faq); [SQLite copyright](https://sqlite.org/copyright.html) | Undated | M/U |
| [23] | Native OS/WSL and local-server lifecycle | [ClickHouse CLI installation](https://clickhouse.com/docs/get-started/setup/self-managed/clickhousectl) | Undated | M/U |
| [24] | Server-free file processing/persistent default | [ClickHouse local](https://clickhouse.com/docs/operations/utilities/clickhouse-local) | Undated | M/U |
| [25] | Experimental Rust embedding/platforms/version | [ClickHouse chDB Rust](https://clickhouse.com/docs/chdb/install/rust); [chdb-rust crate](https://docs.rs/crate/chdb-rust/latest) | Undated / 2026-11-05 crate | M/U |
| [26] | Insert boundaries/experimental transactions | [ClickHouse transactions](https://clickhouse.com/docs/guides/developer/transactional) | Undated | M/U |
| [27] | Official HTTP Rust client/license | [ClickHouse Rust client](https://github.com/ClickHouse/clickhouse-rs) | Undated | M/U |
| [28] | Parts, merging, concurrent reads, TTL | [ClickHouse MergeTree](https://clickhouse.com/docs/engines/table-engines/mergetree-family/mergetree) | Undated | M/U |
| [29] | Joins/windows | [ClickHouse feature journey](https://clickhouse.com/clickhouse/feature-journey); [26.8 presentation](https://presentations.clickhouse.com/2026-release-26.8/) | Undated / 2026-08 | M/U |
| [30] | Available versions/license | [ClickHouse packages](https://packages.clickhouse.com/); [26.10 announcement](https://clickhouse.com/blog/clickhouse-release-26-10); [engine repository](https://github.com/ClickHouse/ClickHouse) | Packages 2026-10-25/26; announcement 2026-11-06 | M/U |

| Ref | Cloud selection evidence | Publisher / source | Publication | Confidence |
|---|---|---|---|---|
| [31] | Local and cloud catalog ownership, compatible concurrent writes and constraints | [DuckLake catalog choices](https://ducklake.select/docs/stable/duckdb/usage/choosing_a_catalog_database), [conflict resolution](https://ducklake.select/docs/stable/duckdb/advanced_features/conflict_resolution), [unsupported features](https://ducklake.select/docs/stable/duckdb/unsupported_features) | Undated | Primary documentation |
| [32] | Native process ownership and hosting cost model | [DuckDB concurrency](https://duckdb.org/docs/current/connect/concurrency), [AWS Lightsail pricing](https://aws.amazon.com/lightsail/pricing/) | Undated | Primary documentation |
| [33] | ClickHouse compute isolation, cost and finite insert retry window | [ClickHouse warehouses](https://clickhouse.com/docs/products/cloud/features/infrastructure/warehouses), [pricing](https://clickhouse.com/pricing), [insert retries](https://clickhouse.com/docs/concepts/features/operations/insert/deduplicating-inserts-on-retries) | Undated | Primary documentation |
| [34] | Conditional creation of immutable uploads | [AWS S3 conditional writes](https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html) | Undated | Primary documentation |
| [35] | Object storage and request charges | [AWS S3 pricing](https://aws.amazon.com/s3/pricing/) | Undated | Primary documentation |
| [36] | Local benchmark, cloud requirements and external-reader contract | [HawkScope workload import](imports/cloud-workload.md) | November 19, 2026 | Local observation and product requirements |

## Staleness map

Check cloud prices for the chosen region before provisioning. Revisit this selection if live external reads, concurrency, offline edit ownership or availability targets change. Recheck the cloud comparison by May 19, 2027.

Generated re-check schedule is recorded in `staleness.json`, from the dated ledger subset in `dated-claims.json`; `claims.json` retains the complete ledger and `undated-claims.json` the unschedulable subset. Undated living docs require checking again at dependency pinning, not treating access date as publication. Dated release claims re-check **2026-11-21**; SQLite's dated pattern/issue source re-checks 2028-08-25 under the pack's 24-month pattern window, but runtime version checks apply before every release. Selection expires for action after 2027-05-08 without refresh. chDB Rust re-checks 2026-12-05; ClickHouse package claim re-checks 2026-11-25. Earliest dated re-check: 2026-11-21. Confirm all version/platform claims again before pinning.

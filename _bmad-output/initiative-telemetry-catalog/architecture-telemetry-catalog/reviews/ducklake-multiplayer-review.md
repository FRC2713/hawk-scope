# DuckLake multiplayer fit review

Date: 2026-11-09. Status: decision input, no backend/provider adoption. Primary web sources below were accessed **2026-11-09**. Recommendations and proposed protocols are explicitly design judgments, not tested product capabilities.

## Recommendation

Keep DuckLake as the preferred **transactional storage pilot**, with immutable Parquet plus an application manifest as the serious fallback. The required cloud direction strengthens DuckLake's case because its documented remote topology already has a shared catalog authority; it does **not** settle first-release packaging, offline reconciliation, or browser sharing. Prefer evaluating one local SQLite-backed DuckLake, then one remote PostgreSQL-backed DuckLake with object storage and analyst-local DuckDB compute. These are separate deployment profiles, not a promise that a SQLite file uploaded to S3 becomes a shared writable database. [S1][S2]

Use one catalog with robot-specific tables unless ownership requires separation. The local handoff's two-writer experiment demonstrated cross-robot atomic commit in one catalog, while the separate-catalog attempt rejected the second database write. That is bounded local evidence, not a remote/cloud benchmark. [L1:77–94]

For a small team, start the cloud comparison with **one publisher and read-mostly shared releases**. A designated desktop process or small broker can accept contributions and publish immutable data/catalog generations; readers query those releases locally. This is a proposed operational simplification, not an adopted service. PostgreSQL is the recommended reference when independent machines need to commit directly to a common writable lake; it is not necessary merely because multiple analysts read shared data. A brokered single owner or read-only publication can avoid the distributed writer requirement. The official frozen/public-read-only path supports that baseline. [S7] Introduce a continuously available remote catalog only when its freshness and direct-write benefits justify operating it. No full SaaS platform is implied.

For offline knowledge/mappings, recommend an application change/reconciliation protocol regardless of where the resulting rows live. Co-locating analytical interpretation tables with telemetry can simplify a query's publication boundary; it does not establish a merge algorithm. First release should preserve stable IDs and internal change ancestry as AD-8 already requires. [L2:69–97]

## What the evidence establishes

The handoff was read in full. Its latest fifteen native trials passed correctness checks and shutdown in a Rust dev host linked to release shared DuckDB. Focused forward-fill favored pruned Parquet; broad workloads, setup and sampled memory favored DuckLake. Full Rust release and cross-platform deployment remain unverified. The sustained and topology trials used local SQLite WAL and synthetic bounded runs, without cloud/network fault or remote catalog evidence. Do not promote their throughput or contention results into multi-machine predictions. [L1:31–86,104–134,325–337]

The existing research recommends a conditional DuckLake pilot and explicitly assigns publication, metadata snapshot, recovery and retention work to both candidates. Architecture AD-8 requires later team sharing while preserving offline use; AD-9 has adopted neither storage backend. Browser links must convey context and support interaction, copying and extension. [L3:18–34,76–90,132–145; L2:81–97]

## Pragmatic topologies

| Topology | Established capability | Fit judgment and remaining work |
|---|---|---|
| Local DuckLake + SQLite + local files | Recommended for multiple local clients; SQLite serializes writers and DuckLake retries lock conflicts. [S1] | Strong local pilot. WAL is same-host only, not a network-filesystem protocol. [S2] |
| Shared DuckLake + PostgreSQL + object storage | Official recommendation for remote multi-user operation. [S1] | Best reference cloud candidate. Clients need catalog connectivity and data access; budget catalog service ownership, networking, upgrades, backups, credentials and maintenance. Analyst-local query execution remains the proposed compute placement. |
| DuckLake + Quack catalog server + shared objects | Current docs describe remote catalog service and require all clients to reach the same data files. [S1] | Real alternative worth retaining, but not enough project-specific operational evidence to prefer it to the PostgreSQL reference. It still introduces a server. |
| Published read-only DuckLake catalog + immutable objects | Official guide serves a read-only catalog through HTTPS; its upload sequence places data before catalog. [S7] | Useful lower-service publication path when readers consume releases and a publisher accepts contributions. Not concurrent online multiwriter storage. Private authentication needs its own validated design; public guide is not authority to make team data public. |
| Plain Parquet + versioned application manifest | Existing local research proposes exact file membership plus interpretation revisions captured together. [L3:76–82] | Credible local and published-release fallback. Cloud publication could use immutable manifests and a conditional head update, but Hawk Scope owns conflicts, schema, retention and recovery. |
| Independently edited offline DuckLake copies | Reviewed transaction documentation establishes consistency inside one catalog, not reconciliation between copies. [S3] | Treat each copy as a separate authority/branch. Exchange logical imports/changes with stable IDs and ancestry; never merge SQLite/DuckDB catalog files or union physical data globs as the synchronization protocol. |

SQLite WAL requires processes on the same host. Consequently, synchronizing the live catalog file through a bucket or shared folder is not the supported local-concurrency mechanism. [S2] The documented distinction is **shared online catalog versus independently edited offline replicas**, not simply local versus cloud files.

## Concurrent publication and interpretation snapshots

DuckLake transactions provide snapshot isolation across data and catalog/DDL changes; a data-changing commit creates a snapshot. [S3] Proposed Hawk Scope layout: keep telemetry, recording identity, field mappings, robot schema references and alignment revisions in ordinary domain tables in that same lake and publish related changes in one transaction. A query captures a lake identity and snapshot plus core interpretation version. If knowledge influenced generated SQL, capture its exact revision and generated SQL too. This is the proposed realization of AD-6, not evidence from the existing benchmarks. [L2:69–79]

A separate application SQLite database requires an explicit common publication token or immutable revision bundle; attaching it does not prove a cross-database transaction. The handoff already demonstrated modeled crashes where data publication and application metadata diverged. [L1:264–271] For plain Parquet, the application manifest must capture data membership and interpretation together, and protect files until queries finish. [L3:80–82]

DuckLake exposes configurable transaction retries; defaults include ten retry attempts. Configuration changes are not snapshot-versioned. [S4] Therefore proposed query-affecting mappings must be versioned domain data, not catalog options. A successful SQL retry also is not the same as semantic resolution of two analysts changing a field's meaning. Validate stale-write preconditions and duplicate-import handling separately. DuckLake does not support primary/foreign-key constraints, so do not assume declaring source IDs enforces exactly-once ingestion. [S5]

## S3 access, publication and lifecycle

DuckDB's S3 extension supports authenticated reads/writes and provider configuration; using a compatible endpoint is a capability to validate, not evidence of identical service guarantees. [S8] Amazon S3 documents strong consistency for object PUT/DELETE and no atomic updates across keys. [S9] Design inference: upload completion cannot itself publish a coherent multi-file analytical generation; a catalog commit or application manifest remains the visibility boundary.

Proposed roles: readers get necessary catalog/data reads; import publishers get validated catalog mutations and object writes; a designated maintainer gets cleanup/delete authority. DuckLake uses catalog authentication, while S3 permissions are separately controlled by IAM/bucket policies with object and bucket resources and temporary credentials. [S5][S10] Test both authorities: catalog-only access must not be mistaken for object access, and raw object access must not be mistaken for fine-grained table authorization. Exact SQL grants and extension operations need testing before claiming least privilege. Do not put reusable writer credentials in shared analysis links.

For the plain-Parquet/published-release alternative, propose unique immutable object keys, a complete manifest, then a compare-and-swap head. S3 offers `If-None-Match` and ETag-based `If-Match`; competing changes can fail rather than silently overwrite. [S11] This primitive is not a complete Hawk Scope sync protocol. Validate the selected provider's semantics, ambiguous acknowledgements, retry deduplication and catalog/manifest restore.

DuckLake cleanup defers physical deletion; its safety guidance depends on readers not outliving retention. Orphan cleanup explicitly protects open transactions in the same DuckDB instance, which does not establish universal remote-writer protection. [S6] Proposed policy: one maintenance authority, conservative deletion windows, explicit preservation of shared-analysis snapshots and reader inputs, and coordinated orphan cleanup. Do not configure independent bucket expiry to remove active lake files. Test interrupted uploads, paused readers, remote open writes and catalog/data backup restoration together. The local handoff restored only a quiescent synthetic backup and showed raw globs exposing logically deleted rows. [L1:301–307]

## Offline reconciliation and browser handoff

Proposed offline unit: a declared local working set containing data plus its complete interpretation snapshot; missing inputs produce an explicit unavailable result. Keep local edits as logical operations with operation ID, entity ID, base revision, author, scope and tombstones. On reconnect, upload immutable source contributions idempotently, reconcile metadata against the common ancestor, then publish one accepted interpretation generation. These are application design requirements derived from AD-6/AD-8, not advertised DuckLake functionality. [L2:69–91]

Merge policy proposal: independent descriptions or distinct entities can merge after invariant checks; competing edits to the same alignment offset or rename target must flag a conflict. Delete-versus-edit, alias collisions, unit/type incompatibility, duplicate imports and replayed acknowledgements require explicit cases. Do not use wall-clock last-write-wins to settle analytical meaning. Both “all application tables in DuckLake” and “telemetry plus dedicated metadata sync” still need this protocol; the latter must additionally bind synchronized metadata revisions to query snapshots. [L2:45–73,85–91]

Browser-link sharing is a separate product contract. Proposed artifact: explanatory context, executable analysis, parameters, chart state, original results, robot/source IDs, query snapshot and interpretation revisions, software version, provenance and access policy. Copying should produce a new analysis identity retaining its parent. A rerun must distinguish original pinned inputs from newer data. This follows AD-10 and the architecture's deferred shared-analysis contract. [L2:93–97,155–157] A published lake can supply data, but the official read-only sharing guide does not establish the required interactive analysis application; it also identifies browser CORS configuration. [S7]

## Small decisive validation plan

These are proposed experiments, not completed work. Reuse local evidence instead of repeating its timings.

1. **Two-machine remote correctness spike:** disposable PostgreSQL catalog and object prefix, two analyst clients and one held query. Race different-robot imports, duplicate source imports, mapping/offset changes and intentional conflicting edits. Require old queries to retain old data AND interpretation; new queries see complete accepted commits. Record retries and network/object requests, not just elapsed time. Failure blocks the proposed cloud topology.
2. **Disconnection/replay fixture:** take two local working sets offline; make compatible and conflicting mapping/knowledge edits plus delete-versus-edit. Reconnect in both orders, duplicate messages, and lose the commit acknowledgement. Require convergent compatible results, durable explicit conflicts, and no duplicated sources. Run this at the logical protocol level for either storage candidate.
3. **Publication/retention/restore fault fixture:** interrupt object upload, commit acknowledgement and cleanup; hold a slow reader and an open remote writer. Require no visible partial generation and no deleted live inputs. Restore catalog plus objects and rerun a pinned analysis. Compare with one immutable-manifest publication path only if the remote service burden is unacceptable.
4. **Deployment and cost gate:** cold offline launch of the actual release CLI/desktop on supported platforms, package and build measurements, then representative remote focused/broad queries with bytes/request counts and measured network conditions. Assign an operational owner and estimate service/storage/transfer costs from measured usage before adoption. The handoff's dev-host result does not satisfy this gate. [L1:104–134,336–337]

Adopt DuckLake only if it demonstrably simplifies publication/snapshot code while meeting packaging and retention gates. Prefer plain Parquet if the implementation remains materially simpler after accounting for its custom manifest/recovery work. Either choice can preserve the required follow-on path; neither should claim offline merge or browser sharing is supplied by the table format.

## Sources

Local evidence (line numbers refer to the files read on 2026-11-09):

- **L1:** [Complete bigdata handoff](../../../../../bigdata/docs/parquet-ducklake-agent-handoff.txt).
- **L2:** [Architecture spine](../architecture-telemetry-catalog.md).
- **L3:** [Storage research](../../research-telemetry-storage/research-telemetry-storage.md).

Primary web documentation; all accessed **2026-11-09**. Living documentation is evidence of stated behavior, not operational certification:

- **S1:** [DuckLake catalog selection](https://ducklake.select/docs/stable/duckdb/usage/choosing_a_catalog_database).
- **S2:** [SQLite WAL](https://sqlite.org/wal.html).
- **S3:** [DuckLake transactions](https://ducklake.select/docs/stable/duckdb/advanced_features/transactions).
- **S4:** [DuckLake configuration](https://ducklake.select/docs/stable/duckdb/usage/configuration).
- **S5:** [DuckLake FAQ: authentication and constraints](https://ducklake.select/faq). Its release-calendar future wording is stale; not used for a version claim.
- **S6:** [DuckLake file cleanup](https://ducklake.select/docs/stable/duckdb/maintenance/cleanup_of_files).
- **S7:** [Public read-only DuckLake on object storage](https://ducklake.select/docs/stable/duckdb/guides/public_ducklake_on_object_storage).
- **S8:** [DuckDB 2.0 S3 API support](https://duckdb.org/docs/2.0/core_extensions/httpfs/s3api).
- **S9:** [Amazon S3 consistency model](https://docs.aws.amazon.com/AmazonS3/latest/userguide/Welcome.html).
- **S10:** [Amazon S3 IAM integration](https://docs.aws.amazon.com/AmazonS3/latest/userguide/security_iam_service-with-iam.html).
- **S11:** [Amazon S3 conditional writes](https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html).

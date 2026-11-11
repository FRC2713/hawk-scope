# Multiplayer correctness experiment results

Executed 2026-11-09. **Nine final checks passed**, including one intentional counterexample: concurrent check-then-insert did not prevent duplicate logical sources. This validates a small remote-protocol topology, not production adoption.

## Actual topology and limits

Separate Python client processes ran DuckDB 2.0.0 with DuckLake `417a9117f5`, PostgreSQL scanner `c0f5a3c0c4`, and httpfs `77392a7207`. They connected over loopback TCP to actual PostgreSQL 17.11 in a disposable Docker Alpine container, and over HTTP to Moto 5.2.5's S3 emulator. All three DuckLake domain tables disabled data inlining, exercising Parquet object writes/reads. The tiny fixture started with one telemetry row and ended with seven. No live telemetry, production credentials, hosted services or paid resources were used. Exact versions and image digest are in [environment.json](environment.json) and [requirements-lock.txt](requirements-lock.txt).

**This is one Windows host, not two physical hosts or cloud S3.** The PostgreSQL server and DuckLake engine are real; the object service is an emulator. No IAM/access-control certification, provider consistency claim, network-partition behavior, power-loss durability, long soak, throughput or latency conclusion follows. Another agent's benchmark ran concurrently; this suite intentionally reports correctness only.

## Results

Canonical evidence: [results.json](results.json), [run.log](run.log), [process-exit.json](process-exit.json), and [probe.py](probe.py). The final process exited 0.

| Check | Result and exact meaning |
|---|---|
| Complete telemetry + interpretation snapshot | PASS. Held transaction retained one row, adjusted sum 1 and interpretation revision 1 after another process committed new telemetry plus offset/revision together. A subsequent query saw two rows, adjusted sum 211 and revision 2. |
| Concurrent publication | PASS. Two separately running clients began independent append transactions, waited at a barrier, then committed; both logical sources appeared exactly once. |
| Sequential duplicate retry | PASS for a **single-owner application protocol**. A stable-source marker and telemetry were committed together; a second sequential client invocation found the marker and skipped reinsertion. One telemetry row remained. This is not distributed exactly-once enforcement. |
| Process failure before publication | PASS. Killed a writer after uncommitted object writes and interpretation edits. Visible state stayed at five rows/sum 536/revision 2; its source marker remained absent. A later retry published one source. No power loss or lost successful-commit response was simulated. |
| Coordinated reader retention and cleanup | PASS. A held reader retained six rows/sum 647/revision 2 while another process deleted a source, changed interpretation and compacted. After explicitly releasing the reader, expiration and cleanup deleted fourteen scheduled files; current state stayed at five rows/sum 1046/revision 3. This tests a policy that **waits for the reader**, not automatic cross-host reader pinning or unsafe concurrent orphan sweeping. |
| Concurrent duplicate-source counterexample | Reproduced as expected. Two clients each observed zero existing markers for the same source before the barrier; both committed, leaving **two markers and two source rows**. The check passes because it demonstrates that naïve source-existence checks do not enforce uniqueness under concurrent publication. |
| Offline reconciliation model | PASS for the small **bespoke in-memory model**. Independent description/offset changes merged identically in both branch orders; competing offsets and delete-versus-rename produced explicit conflicts; duplicate operation IDs applied once. No production sync implementation, durable outbox, reconnect transport, lake-fork merge or crash-safe replay was tested. |
| Analysis descriptor and object availability | PASS. Saved explanatory context, SQL, original result, interpretation, engine, lake identity and snapshot; HEAD requests found ten nonempty currently listed objects. This list includes retained/untracked objects and is not an exact logical snapshot manifest. No browser application, portable export, historical rerun guarantee or completed read/interact/copy/extend workflow was tested. |
| Plain-manifest publication primitive | PASS in Moto. HTTP `If-None-Match` created a head, matching ETag updated it, stale ETag returned 412. This is an emulator control, not an AWS/provider conformance test or a complete sync protocol. |

The [analysis descriptor](analysis-descriptor.json) is evidence of the proposed contract shape. Its disposable lake and object service were removed after validation; it deliberately is not a runnable published analysis.

## Failures and corrections preserved

The first container port, 55439, was unavailable under Windows port reservations; loopback port 15439 worked. The first run completed the first four engine checks but Python result conversion during snapshot expiration required missing `pytz`; [attempt-1-results.json](attempt-1-results.json) and [attempt-1-run.log](attempt-1-run.log) preserve that tooling failure. Installed `pytz` privately and reran with a fresh database.

[Attempt 2](attempt-2-results.json) passed all nine checks with a simpler sequential duplicate counterexample. The final run strengthened that case to actual concurrent clients and regenerated all canonical results from a clean disposable database. The final harness matches the canonical run. No failing engine behavior was relabeled a harness success; the duplicate-source result is explicitly a demonstrated application hazard.

## Resource accounting and cleanup

- PostgreSQL hard limit: 128 MiB, 0.25 CPU, 96 MiB tmpfs data directory; shared buffers 16 MiB, work memory 1 MiB.
- Each DuckDB client: one thread, 48 MB engine memory setting. These settings are not whole-process RSS caps.
- Final sampled Python process-tree peak: 336,244,736 bytes. Adding the entire PostgreSQL memory ceiling gives 470,462,464 bytes (448.7 MiB), below the 512 MiB task budget. Samples were every 100 ms and may miss brief peaks; pre-existing Docker VM baseline is excluded. This is measured evidence rather than a universal process-level hard bound.
- Peak retained private file accounting at run completion: 144,706,667 bytes; downloaded image reported 117,214,862 bytes. Their sum is 249.8 MiB. Docker's backing-VHD allocation and installation transient peaks were not precisely attributed; image files plus private dependencies were comfortably below 512 MiB. Actual S3-emulated payload totaled 4,756 bytes.
- Final run free space began at 49,476,366,336 and ended at 49,487,630,336 bytes, both above the 40 GiB floor. Parallel work means system-wide free-space changes cannot be attributed solely to this suite.
- Stopped and removed the task-owned PostgreSQL container and newly downloaded image; the emulator stopped in the harness `finally` block. **Private dependencies/extensions remain** in ignored `runtime/` (approximately 138 MiB): automatic approval policy rejected both the checked-path cleanup and an exact literal-path recursive deletion, reporting “blocked by policy.” No bypass was attempted. Versions and results are preserved; no production data or services were changed. See [cleanup.json](cleanup.json).

## Decision implications

The test supplies concrete support for DuckLake with a remote SQL catalog and client-local compute preserving data plus interpretation snapshots across independent clients. The duplicate-source race strengthens the small-team recommendation to start with one publisher or explicitly serialized publication. Moving to PostgreSQL alone does not make a source-existence check safe.

Offline reconciliation and analysis delivery remain separate application work. The model demonstrates a useful acceptance fixture, not a chosen sync engine. Active-reader coordination and object cleanup need an explicit policy; this suite only validated deletion after reader release. Cloud-provider/IAM validation, real network faults, catalog+object backup restoration, cross-platform native release packaging and browser handoff remain open. No larger performance run is justified by these correctness fixtures.

## Reproduction

Use a fresh task-owned database and object emulator for each invocation; `probe.py` creates its tables and does not reset an existing database. Do not point it at production services. It is hard-coded to disposable loopback ports and fixture credentials. Required existing Python packages: `duckdb==2.0.0`, `psutil==7.2.2`; install the private packages from `requirements-lock.txt` into `runtime/deps`. The tested Python was 3.14.2 Windows x64.

The private runtime is currently retained. If it is removed later, from this directory install the private dependencies with `python -m pip install --target runtime/deps -r requirements-lock.txt --no-cache-dir`. Install httpfs using a DuckDB connection whose `extension_directory` is the absolute `runtime/extensions` path. DuckLake and PostgreSQL extensions must also be available in the normal cache, matching recorded revisions; the harness loads those existing extensions. Reproduction requires an image download and, if the runtime is removed, dependency downloads; it is not a packaged offline test.

Start the same pinned PostgreSQL image (digest in `environment.json`) with container name `hawk-multiplayer-probe`, `--memory 128m --cpus 0.25 --tmpfs /var/lib/postgresql/data:rw,size=96m`, binding `127.0.0.1:15439:5432`, environment `POSTGRES_DB=hawk_probe`, `POSTGRES_PASSWORD=disposable-probe-only`, and PostgreSQL arguments `-c shared_buffers=16MB -c max_connections=12 -c work_mem=1MB`. Run `python probe.py`, then stop/remove only this fixture container. Port 15009 must also be free for the local emulator. Inspect `results.json` rather than assuming every successful counterexample means the application behavior is safe.

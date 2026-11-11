# Production runtime baseline and acceptance evidence

Status: implementation in verification; story acceptance remains incomplete. Do not infer native human validation or power-loss durability from process tests.

The 2026-11-11 desktop simplification has separate [build, regression and native inspection evidence](desktop-redesign-verification.md). It changes desktop interaction, not the shared core/CLI contracts or the outstanding human/packaging acceptance requirements below.

## Runtime identity

- Rust 1.96.0, host `x86_64-pc-windows-msvc`; exact Rust dependency graph in root Cargo.lock.
- duckdb crate / libduckdb-sys 1.20000.1; native DuckDB v2.0.0, source `d54cbbe3df17e8e5ce68312f483b4155836112aa`.
- DuckLake signed Windows extension build `417a9117f5`; SHA-256 `7911b129dc10b725c7d8ba59b840f5dadf64622f751ebed250aa9d28242b1bbf`.
- SQLite extension source `e223dc01493414cef6d5960744f1e048d59fc592`, rebuilt with SQLite **3.54.1**. SQLite source ID: `2026-10-16 14:45:20 555e07ef33f69a0957d24d8e555b702464a131d6f1607f4c3c1e4551e8e6ca76`.
- Official SQLite amalgamation ZIP SHA-256 `0a9c8e34352dad46006aa82836d5383bff9dc6bc9ce5a60553c05aa30e6ad1f9`; sqlite3.c SHA-256 `0c657666d819f261cc4007526ad57e1669de9949df7a8ea847aa284a2bf0ee52`.
- Locally built Windows SQLite extension SHA-256 `6318a5c4efca440f7c4453c26030032f765e25b33b7c57d6831674f968a428d8`. Rebuilds can differ in binary metadata; each package records its own hashes in runtime/<platform>/manifest.json.
- wpilog-polars 0.1.0 pinned to `fb2a65bae3a825692f5dfb43dd1f102385208977`; integration uses DataLogReader records, never DataFrame timestamp grouping.
- Optional eframe 0.37.0. GPUI is confined to the historical package.

The stock v2.0.0 SQLite extension reports SQLite 3.38.1, which lacks the WAL-reset fix. It is not an acceptable production package. [SQLite documents the fix](https://www.sqlite.org/wal.html#walreset) in 3.51.3 and later (with specific older backports). The patched runtime reports 3.54.1 from the actual SQLite extension, and `PRAGMA journal_mode` reports `wal`. Core connections reject a different SQLite version or non-WAL mode. Bundled rusqlite only initializes/checks journal mode before attachment; durable library tables and telemetry are accessed through DuckLake.

Build-time packaging is online; application execution is offline. Only DuckLake and SQLite extensions are loaded from explicit packaged paths; parquet and core functions are linked into DuckDB. Autoload/install are disabled. Local SQLite builds are unsigned, so trusted bootstrap permits unsigned loading; user SQL cannot LOAD, INSTALL or change settings. This is not a hostile-SQL sandbox.

## Local build and probes

Observed on Windows x64 with Visual Studio 2022 Build Tools MSVC 19.44.35211, Windows SDK 10.0.26100.0. OS: Microsoft Windows 11 Pro 10.0.26200 (build 26200). Native human checks remain outstanding.

The local SQLite build used its pinned source and DuckDB v2.0.0 headers. The first full CMake attempt was stopped to avoid recompiling DuckDB already built by Cargo. The extension was linked against that exact libduckdb-sys 1.20000.1 static library, with its MSVC dynamic CRT setting matched in the extension objects. The final extension loaded successfully in DuckDB 2.0.0 and in the application tests. The packaging script uses the conventional complete CMake build for a clean host; that clean-build path still needs independent CI evidence.

`hawk-scope --library PATH runtime` reports native version, extension builds, SQLite source ID, WAL mode, decoder pin and packaged hashes. `HAWK_SCOPE_RUNTIME` selects an explicit package directory. Install runtime/<platform> beside the application binary. Source packaging scripts pin source revisions and verify the SQLite download hash. No runtime binary or private telemetry is tracked in Git.

## Verification ledger

Completed local automated checks:

- Core/CLI builds exclude GUI crates; optional desktop type-checks.
- Synthetic preservation covers equal-time observations, exact integers above 2^53, arrays, custom/schema bytes, entry reuse and an incomplete tail.
- Byte-identical originals, reopen, robot ordering, same-robot renamed duplicates, changed same-name content and cross-robot required-choice outcomes.
- Actual runtime analytical CTE/window reads, typed results, explicit truncation, direct/indirect mutation rejection and prior-data preservation on decoder failure.
- Separate processes prove stable reader membership across publication, bounded writer waits, and termination during publication followed by safe reopen/retry.

The required `powershell -NoProfile -File scripts/verify-story-2-1.ps1` run exited **0**. It passed formatting, 11 public tests, the optional desktop check, and the complete private-fixture oracle:

- Q5: **1,228,819 observations**; every field's ordered values/types/timestamps/source sequence matched the pinned record API. Retained original bytes matched, with event MAREA and match 5.
- Practice: **7,529,124 observations**; every field's ordered values/types/timestamps/source sequence matched. Retained bytes matched and exactly one practice session was asserted.
- The full private oracle took **1439.41 seconds** in the unoptimized Windows build. Comparisons reuse a held snapshot instead of reopening the catalog for each field.

An earlier practice attempt failed with native allocation failure while parallel linking exhausted host commit/pagefile capacity. Cargo builds are now serial, and publication buffers narrow values in batches of at most 8,192 observations per field, with only one telemetry appender open at a time. The final run's sampled private allocation stayed below 604 MiB; this is not a rigorous peak-memory measurement. Imports allow 30 minutes by default; query/discovery deadlines remain 120 seconds. Callers can explicitly override the CLI deadline.

Two narrow corrections followed the expensive run: rejecting fixed-size ARRAY/nested UHUGEINT outputs that the binding cannot encode losslessly, and canonical absolute source-path provenance for relative CLI inputs. They do not alter WPILog observations. Their focused coverage and the complete final public suite passed: **12 tests** (6 catalog, 2 CLI, 4 process). The raw command output is recorded in `target/public-verification.log`; desktop and formatting checks are in `target/desktop-verification.log` and `target/format-verification.log`. `target/fixture-verification-observed.log` contains explicitly labeled outcome excerpts from tool session 73089, not a continuous raw stdout log. Runtime diagnostics are captured in `target/runtime-verification.json`.

Required Windows development evidence still outstanding:

- Linux x64 and Apple Silicon macOS builds and runtime tests are deferred to release preparation, not development gates. Support and build/package definitions remain required.
- Human native desktop import/browse/raw-query journey on Windows, including keyboard/scaling, shutdown and error-state review.
- Windows clean-host packaging and installed executable offline journey. Linux/macOS equivalents are deferred to release preparation.
- Native power-loss durability evidence; Windows uses MoveFileExW with WRITE_THROUGH plus file flush, and Unix flushes the containing directory. Process termination tests are narrower than power loss.

No tests may silently skip a missing fixture/runtime and be represented as full acceptance. The ordinary public suite explicitly ignores the private-fixture test; scripts/verify-story-2-1.ps1 requires both fixture paths and runs it. Network filesystems and unsupported direct third-party writers are outside the local locking contract. No reclamation, backup, regeneration, charting or saved history is introduced.

Development policy update, 2026-11-11: Windows is the incremental acceptance target throughout development. Linux/macOS verification is required before distributing a supported release on those platforms, not for every story or epic handoff. This supersedes earlier per-increment three-platform gates; it does not claim unrun checks passed.

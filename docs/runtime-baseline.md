# Production runtime baseline and acceptance evidence

Status: **Story 2.1 accepted**. Implementation, thorough review and local Windows verification passed; the user confirmed the desktop import/browse/SQL/close/reopen journey and subsequently confirmed the remaining Windows bundle acceptance on 2026-11-11. The final acceptance record below distinguishes user-reported evidence from agent-operated checks. Do not infer broader native validation or power-loss durability from process tests.

The 2026-11-11 desktop simplification has separate [build, regression, native inspection and user acceptance evidence](desktop-redesign-verification.md). It changes desktop interaction, not the shared core/CLI contracts or the outstanding packaging acceptance requirement below.

## Runtime identity

- Rust 1.96.0, host `x86_64-pc-windows-msvc`; exact Rust dependency graph in root Cargo.lock.
- duckdb crate / libduckdb-sys 1.20000.1; native DuckDB v2.0.0, source `d54cbbe3df17e8e5ce68312f483b4155836112aa`.
- DuckLake signed Windows extension build `417a9117f5`; SHA-256 `7911b129dc10b725c7d8ba59b840f5dadf64622f751ebed250aa9d28242b1bbf`.
- SQLite extension source `e223dc01493414cef6d5960744f1e048d59fc592`, rebuilt with SQLite **3.54.1**. SQLite source ID: `2026-10-16 14:45:20 555e07ef33f69a0957d24d8e555b702464a131d6f1607f4c3c1e4551e8e6ca76`.
- Official SQLite amalgamation ZIP SHA-256 `0a9c8e34352dad46006aa82836d5383bff9dc6bc9ce5a60553c05aa30e6ad1f9`; sqlite3.c SHA-256 `0c657666d819f261cc4007526ad57e1669de9949df7a8ea847aa284a2bf0ee52`.
- Original Windows SQLite extension SHA-256 `6318a5c4efca440f7c4453c26030032f765e25b33b7c57d6831674f968a428d8` (historical). The resumed conventional build uses `21767701412cf4be828ddc8c2ae6c07f122024b4c31616d8ee79c19852748be9`. Rebuilds can differ in binary metadata; each package records its own hashes in runtime/<platform>/manifest.json.
- wpilog-polars 0.1.0 pinned to `fb2a65bae3a825692f5dfb43dd1f102385208977`; integration uses DataLogReader records, never DataFrame timestamp grouping.
- Optional eframe 0.37.0. GPUI is confined to the historical package.

The stock v2.0.0 SQLite extension reports SQLite 3.38.1, which lacks the WAL-reset fix. It is not an acceptable production package. [SQLite documents the fix](https://www.sqlite.org/wal.html#walreset) in 3.51.3 and later (with specific older backports). The patched runtime reports 3.54.1 from the actual SQLite extension, and `PRAGMA journal_mode` reports `wal`. Core connections reject a different SQLite version or non-WAL mode. Bundled rusqlite only initializes/checks journal mode before attachment; durable library tables and telemetry are accessed through DuckLake.

Build-time packaging is online; application execution is offline. Only DuckLake and SQLite extensions are loaded from explicit packaged paths; parquet and core functions are linked into DuckDB. Autoload/install are disabled. Local SQLite builds are unsigned, so trusted bootstrap permits unsigned loading; user SQL cannot LOAD, INSTALL or change settings. This is not a hostile-SQL sandbox.

## Local build and probes

Observed on Windows x64 with Visual Studio 2022 Build Tools MSVC 19.44.35211, Windows SDK 10.0.26100.0. OS: Microsoft Windows 11 Pro 10.0.26200 (build 26200). The current desktop journey has user-confirmed human acceptance; broader keyboard/scaling coverage is limited to the cases recorded in the desktop verification document.

The initial local SQLite build used its pinned source and DuckDB v2.0.0 headers, reusing the exact libduckdb-sys 1.20000.1 static library with matching MSVC dynamic CRT settings. During the resumed run, the conventional complete CMake path built DuckDB and the SQLite extension from the pinned source tree without that reuse. The successful confirmation command and installed-runtime checks are recorded below. Independent CI/clean-host evidence remains separate from this development-host source build.

`hawk-scope --library PATH runtime` reports native version, extension builds, SQLite source ID, WAL mode, decoder pin and packaged hashes. `HAWK_SCOPE_RUNTIME` selects an explicit package directory. Install runtime/<platform> beside the application binary. Source packaging scripts pin source revisions and verify the SQLite download hash. No runtime binary or private telemetry is tracked in Git.

## Original implementation verification (historical)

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

Outstanding acceptance evidence and verification limits:

- Linux x64 and Apple Silicon macOS builds and runtime tests are deferred to release preparation, not development gates. Support and build/package definitions remain required.
- Windows clean-host packaging and installed executable offline journey. Linux/macOS equivalents are deferred to release preparation.
- Native power-loss behavior has not been empirically tested. Windows uses MoveFileExW with WRITE_THROUGH plus file flush, and Unix flushes the containing directory. The story's process-termination and injected-failure checks are narrower than a physical power cut; no power-loss pass is claimed.

No tests may silently skip a missing fixture/runtime and be represented as full acceptance. The ordinary public suite explicitly ignores the private-fixture test; scripts/verify-story-2-1.ps1 requires both fixture paths and runs it. Network filesystems and unsupported direct third-party writers are outside the local locking contract. No reclamation, backup, regeneration, charting or saved history is introduced.

Development policy update, 2026-11-11: Windows is the incremental acceptance target throughout development. Linux/macOS verification is required before distributing a supported release on those platforms, not for every story or epic handoff. This supersedes earlier per-increment three-platform gates; it does not claim unrun checks passed.

## Resumed Windows verification, 2026-11-11

The user explicitly answered **“Yes, it passed”** when asked about the current Windows app's required human import → browse fields → run SQL → close/reopen journey. This is user-confirmed acceptance, separate from the agent-operated catalog-tree and result-scroll recheck recorded in [desktop verification](desktop-redesign-verification.md). It does not claim every Windows scaling setting, screen-reader behavior or power-loss scenario was tested.

The new `scripts/package_application.py` assembles an already-built executable and hash-verified extensions into a fresh destination. Windows packages include app-local Visual C++ runtime DLLs because the executable imports MSVCP140, VCRUNTIME140 and VCRUNTIME140_1. The package manifest records file hashes and the packaging source revision/dirty state; those source fields are not an attestation that an arbitrary supplied executable was compiled from that revision. CI now assembles this application artifact and includes desktop regression tests.

Initial checks during resume: formatting passed, all **20 desktop library tests** passed, and both Python packaging scripts passed bytecode compilation. Application assembly succeeded at `target/story-2-1-package-initial` using catalog-tree executable SHA-256 `69103f607557909f4968a82dcfa48492f8410f2418923c677ebabf1baa5145b4` and the previously verified SQLite extension. This initial package was a packaging-helper check. The conventional CMake build and its confirmation are documented below; subsequent review corrections have their own final verification evidence.

Independent clean-host validation is unavailable in this session: Windows Sandbox, VMware and VirtualBox executables were absent, and Hyper-V VM inspection reported insufficient permission. No virtualization/security configuration was changed. A relocated application on this development machine remains narrower evidence than a separate clean host.

### Conventional runtime build and installed smoke

The initial conventional build completed its artifacts, but its tool session lost the logging parent before final status collection. A subsequent incremental `python scripts/package_runtime.py` invocation completed with **exit 0**, with continuous output in `target/package-runtime-resume-confirmed.log`. The final packaged SQLite extension SHA-256 is `21767701412cf4be828ddc8c2ae6c07f122024b4c31616d8ee79c19852748be9`; DuckLake remains `7911b129dc10b725c7d8ba59b840f5dadf64622f751ebed250aa9d28242b1bbf`. The earlier hashes above identify historical artifacts only; binary relinking metadata can change hashes.

`scripts/verify-installed.ps1` creates a new disposable library and a deterministic synthetic WPILog, then exercises the package executable from outside its package directory with `HAWK_SCOPE_RUNTIME` cleared. It checks import, reopen/discovery, match identity, exact integers and equal-time observations, opaque bytes, duplicate skipping, mutation rejection, retained-original hashes and the actual SQLite/WAL runtime. It writes `verification.json` with OS, executable hash, runtime identity and the scope of the evidence. It refuses an existing evidence directory and never deletes existing data. Windows packages include it under `verification/`.

This installed check first passed on `target/story-2-1-package-runtime-smoke` using the earlier catalog-tree executable and the new conventional runtime; evidence is `target/story-2-1-installed-runtime-smoke/verification.json`. The final-code build was then assembled and verified separately as recorded below. Neither a local relocation nor a proxy setting establishes independent host cleanliness or physical network isolation.

### Final reviewed build

All four thorough review lenses completed. The demonstrated cancellation, bounded input/result, streaming, timeout, metadata-identity and packaged-runtime fallback defects were corrected. Independent decoder conversion, retained-data integrity, uncertain-commit reconciliation, live snapshot values and desktop catalog mapping now have direct regression coverage. Follow-up edge review found no remaining concrete defect. The installed verifier's numeric-coercion and missing-runtime gaps were also fixed, with a passing installed run and a negative development-directory check.

`powershell -NoProfile -File scripts/verify-story-2-1.ps1` exited **0** after **1883.53 seconds**. Its continuous output is `target/story-2-1-final-verification.log`:

- Formatting, **18 core/CLI/process tests**, desktop type-check and **23 desktop-enabled library tests** passed.
- The independent real-fixture oracle passed in **1614.74 seconds**: Q5 **1,228,819** observations and practice **7,529,124** observations matched every field's ordered values/types/timestamps/source sequence. Complete field discovery, retained-original bytes, MAREA match 5 and exactly one practice session were verified. Expected values come directly from the pinned decoder record API without the production conversion/encoding helpers.
- `cargo build --locked --features desktop` passed; log `target/story-2-1-desktop-final-build.log`. Executable SHA-256: `29ff33745be7bcc1cf436e3d13dc841ecbda0e3b876d48392d48bbc3b0986dcf`.

The desktop-enabled executable and conventional runtime were assembled at `target/story-2-1-windows-candidate`. The included synthetic installed check passed; evidence: `target/story-2-1-installed-candidate/verification.json`. A separate packaged CLI run imported the actual Q5, reopened one MAREA match-5 session, discovered **606 field bindings**, queried all **1,228,819** raw rows and checked source attribution/order and retained-original SHA-256. Evidence: `target/story-2-1-packaged-q5/verification.json` and `target/story-2-1-packaged-q5.log`. Both checks ran outside the package directory with `HAWK_SCOPE_RUNTIME` cleared and confirmed actual SQLite **3.54.1 / WAL**.

Delivery paths are `target/story-2-1-windows-final` and `target/HawkScope-Windows-x64-story-2.1.zip`, assembled from those tested executable/runtime bytes with the current docs and committed source revision recorded in `package-manifest.json`. This is an unoptimized Windows verification build. It includes app-local CRT DLLs and `verification/verify-installed.ps1`, but no private log or generated library. An optional additional native check of this package stopped on physical Escape before any window state was observed; the earlier completed native checks and user-confirmed human acceptance remain the native evidence.

The independent Windows clean-host offline desktop/CLI journey was the remaining gate when this build was delivered. No independent host was available to the agent and no remote CI was dispatched. The README retains the bundle-only verification procedure.

### User acceptance closes Story 2.1

On 2026-11-11, in direct response to the delivered bundle and instructions identifying the clean-host Windows check as the sole remaining gate, the user confirmed: **"yes it works, are we done with 2.1"**. This is recorded as user-reported acceptance of that remaining check and closes Story 2.1, together with the earlier explicit human desktop pass and the automated evidence above. No separate host build details or verification JSON were supplied in this confirmation; it is not an additional agent-operated or CI result.

The accepted implementation is commit `02108ef3d24ee0fe55b024409759404998fc0784`, delivered in `HawkScope-Windows-x64-story-2.1.zip`. Linux/macOS verification remains deferred to release preparation under the agreed policy. No required Story 2.1 work remains open.

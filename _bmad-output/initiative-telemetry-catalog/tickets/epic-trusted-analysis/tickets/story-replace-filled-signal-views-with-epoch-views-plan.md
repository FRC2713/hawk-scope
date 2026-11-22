---
title: 'Replace filled signal views with epoch views'
type: 'feature'
ticket: 17
created: '2026-11-22'
status: 'in-progress'
baseline_revision: '14d2914'
route: 'full'
route_source: 'auto'
risk: 'high'
review: ''
review_source: ''
lenses_ran: []
review_loop_iteration: 0
context:
  - '{project-root}/AGENTS.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `signals` takes about 80 seconds for a two-column query over ten matches, and the test suite takes about 40 minutes.

**Approach:** Follow the story in order: runtime test (criterion 1, passed), test speed (criteria 13–15), then the views, checker, consumers and contracts.

## Boundaries & Constraints

**Always:** Run builds, suites and experiments one at a time under an OS memory cap (4 GiB for builds). Keep every test and assertion. Keep 4 test threads and 1 build job.

**Never:** Touch the user's library, reset it without asking, or raise a cap or memory limit without approval.

</frozen-after-approval>

## Tasks & Acceptance

**Execution:**
- [x] Runtime test -- criterion 1 -- `_bmad-output/verification/story-3.17/results-2.md`
- [x] `Cargo.toml` -- build only bundled DuckDB at `opt-level = 2` in dev -- criterion 13
- [x] `tests/` -- one or two integration test programs -- criterion 14
- [x] ~~`tests/common/` -- share fixtures that nothing writes -- criterion 15~~ dropped by the user
- [x] Segment bounds, both views and publication -- criteria 2–4, 6, 7, 9, 11
- [x] Query checker on DuckDB's parser, with the `json` feature -- criterion 10
- [x] Desktop, CLI, skills, guide and contracts -- criteria 5, 8, 10, 12 (older verification scripts and handoff docs remain; see results-3.md)

**Acceptance Criteria:**
- The story's numbered criteria. They are not repeated here.

## Implementation Notes

- 2026-11-22 baseline at `c66e538`, 4 GiB cap, 4 threads: suite about 40 minutes (2,392 s wall, 562 MiB peak) for 291 tests and 2 ignored. Test build 313 s incremental, 3,439 MiB peak. `external_recovery` 121.1 s, library tests 500.6 s, CLI tests 301.7 s.
- 2026-11-22 criterion 13 (`opt-level = 2` for `libduckdb-sys`; `debug = 0` and so DuckDB's `NDEBUG` unchanged): suite 1,051 s, 565 MiB, 291 passed and 2 ignored. `external_recovery` file alone 56.3 s. One-time build 1,619 s, 3,426 MiB.
- 2026-11-22 criterion 14 (`tests/integration`, `tests/isolated`): suite 894 s, 636 MiB, 291 passed and 2 ignored. Incremental test build 46 s after a check, 3,189 MiB. All 293 test names match the earlier list, and selection by name works. Timing and shared-state tests run one at a time in `isolated`. `--no-default-features` type-checks, and the 5 Python consumer tests pass.
- The diagnostics summary test now filters the process-wide log to its own files. No assertion was removed.
- 2026-11-22 criterion 15 measurement, not implemented: `common::setup` 1.04 s (92 calls), readable consumer setup 7.8 s (2 integration calls, both write history), tiny import 1.28 s, query 0.54 s, file copy of an empty library 0.009 s. Few tests write nothing, so live sharing saves seconds. Copies of templates would save an estimated 30–60 s of 894 s and would need every absolute DuckLake path rewritten, or a test could write into the template. The user dropped criterion 15.

- 2026-11-22 implementation: suite 933 s, 289 passed, 1 transient backup file lock that passed alone twice; 5 Python consumer tests pass. Criterion 11 summary 1.19 s and 207 MiB over ten matches, busiest match 1.21 s and 464 MiB; open and validate 0.85 s. Evidence and the remaining gaps: `_bmad-output/verification/story-3.17/results-3.md`.

## Verification

**Commands:**
- `cargo test --all-targets --no-fail-fast -- --test-threads=4` -- expected: the baseline's tests all pass
- `python -B -m unittest discover -s tests -p test_readable_consumers.py -v` -- expected: 5 pass

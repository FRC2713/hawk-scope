# Post-review verification

Observed on Windows, 2026-11-06, after the tick-overflow and recording-identity fixes.

- `cargo fmt --check`: passed, no output.
- `cargo test --locked`: passed, 13 tests total (9 library, 2 numeric Plot, 2 CLI), no ignored tests or failures.
- `cargo build --locked`: passed, warning-free; incremental build 1.84 s.
- `python tests/windows_interrupt.py`: passed; exit 130 with cancellation JSON, 6.83 ms signal-to-exit sample, subsequent catalog recovery passed.

New regression checks: `large_valid_domain_ticks_and_projections_stay_finite` proves a valid [0, 1e308] domain produces finite ticks/projected positions; `raw_time_uses_exact_recording_identity_not_label_suffix` distinguishes `sensor / B` from exact `B` and verifies raw rows stay unchanged.

The Kit interaction screenshots precede these two narrow edge-case patches; ordinary fixture plotting and controls are unchanged. The earlier full command transcript is in `kit-verification.log`.

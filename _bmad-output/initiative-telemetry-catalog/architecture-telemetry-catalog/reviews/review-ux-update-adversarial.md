# UX update adversarial gate

Verdict: PASS; no pair of compliant implementations was found that creates a new ungoverned cross-feature semantic divergence.

Attempted competing implementations:

1. Desktop runs draft SQL and overwrites its saved analysis, while CLI records only an execution. The first violates AD-11: working edits require explicit save and execution remains separate.
2. History restores today's saved chart while another adapter restores the execution's recorded chart. The first violates AD-11; missing historical configuration cannot be silently replaced.
3. Desktop overwrites a concurrently changed mapping while CLI rejects stale writes. The first violates AD-12; both must preserve local work and committed state.
4. Alignment apply recalculates a correction after preview while another implementation commits the reviewed candidate. The first violates AD-4; candidate input changes require another preview.
5. Import cancels and removes earlier successful files while another adapter retains them. The first violates AD-3 and AD-12.
6. Two storage features choose incompatible revision or snapshot mechanisms. They cannot both comply: Deferred requires one shared contract before dependent implementation, preserving AD-6 and AD-12.

Allowed variations such as transaction encoding, chart schema and platform folder-opening mechanics remain behind shared implementation gates or the UX contracts. These are not additional initiative-level decisions. The existing duplicate-publication experiment is acknowledged rather than mistaken for a solved production contract.

Findings: none; no new user decision required.

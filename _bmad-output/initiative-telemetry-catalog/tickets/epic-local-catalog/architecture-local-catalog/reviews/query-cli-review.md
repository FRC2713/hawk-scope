# Raw-query/CLI proposal review

Reviewed 2026-11-11 against local LC-1 through LC-10 and the storage-contract proposal. Verdict: coherent proposal with two related recovery-contract clarifications required before API adoption. No runtime enforcement or encoding validation is claimed.

## Fix before adoption

1. **A caller cannot reliably reuse an operation ID lost with the first response.** The CLI outcome section directs callers to reuse operation IDs after a broken output pipe, while the operation surface only accepts paths, robot and choices and the storage proposal allocates IDs during preparation. If publication commits but the entire response is lost, the caller may never receive the ID needed for reconciliation. Specify an optional caller-supplied mutation/batch identity known before execution, bind it to a request fingerprint, and expose a shared reconciliation/status operation. For a batch, define stable per-file identities under that supplied ID. A caller-generated ID is sufficient; no service or new storage backend is needed. Query `request_id` should remain distinct from durable mutation identity.

2. **Per-file results need an explicit indeterminate publication state.** The error vocabulary includes `indeterminate commit`, but `data.files` only allows imported, duplicate_skipped, failed, cancelled or not_processed. None faithfully represents a source that may already have committed when recovery cannot read the catalog. Define `indeterminate` (or an equally explicit commit-state field), retain the operation ID and reconciliation instruction, and prohibit treating it as ordinary failed-file replay. This preserves the existing storage rule and avoids automation assuming rollback from a nonzero exit.

## Confirmed

- SQL alone selects participating data; generated raw relations preserve rows and attribution without adding a hidden source selector.
- Presence metadata distinguishes missing observations from explicit nulls. Type/source identities and equal-time sample multiplicity remain intact.
- Ordered column descriptors plus row arrays preserve duplicate labels. Exact integers/decimals are not routed through JSON floating-point numbers; special float values and binary/nested types have explicit encodings.
- Output caps are visible and distinct from SQL filtering. No second query is run to count or paginate a different snapshot.
- Read-only attachment, parsed capability checks and locked configuration are treated as complementary layers. The proposal explicitly does not claim that a SELECT prefix or path allow-list enforces read-only behavior.
- Snapshot lifetime and cursor cancellation are consistent with the storage proposal. Later history writes remain separate shared-core mutations.
- No live-recording detection/waiting workflow or hosted-security infrastructure was added.

## Appropriate remaining gates

Parser/binder capability inspection in the selected native runtime and DuckLake reads under the proposed locked external-access settings must be demonstrated before declaring enforcement complete. The document already leaves this open and forbids a permissive fallback. Exact temporal/nested encodings and limits remain explicit pre-API decisions. Single-statement execution and catalog-only external-access scope are new proposed interface restrictions and must remain visibly proposed until accepted. These are not reasons to add a source-selection layer or broaden the epic.

No source documents were edited by this review.

Author resolution (2026-11-11): Both findings addressed in the proposal: caller-supplied operation IDs and durable batch/child identities survive a lost first response; operation inspection reconciles outcomes; per-file indeterminate state avoids claiming rollback or success without evidence. Native enforcement remains unverified.

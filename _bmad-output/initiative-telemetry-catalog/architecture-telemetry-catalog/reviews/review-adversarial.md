# Adversarial architecture review

Verdict: suitable for initiative-level finalization with one medium contract-gate clarification. No critical or high findings. Storage and synchronization choices are deliberately gated; this review does not require selecting them now.

## Medium: direct SQL mutation authority is not explicitly assigned

Two compliant feature implementations could diverge:

- The query feature executes arbitrary user SQL through the shared core, exposing persistent catalog or interpretation tables as writable relations.
- The mapping/knowledge feature also uses the shared core, but assumes every persistent edit passes through its mutation operations so change tracking and publication rules are maintained.

Both use the shared core under AD-1. Existing-query snapshots can remain intact under AD-6. Yet a SQL UPDATE can bypass the interpretation feature's validation/change tracking, and the two features disagree about who owns persistent writes. Alternatively one interface may allow persistent SQL writes while another silently restricts them.

Recommended small fix: add SQL mutation authority to the explicitly shared query-contract gate. Before the query feature is implemented, settle which SQL operations are permitted and how any persistent writes participate in the same catalog/interpretation mutation and publication rules. This can remain a downstream decision; it does not require choosing read-only SQL, banning temporary analysis tables, or creating a new subsystem in this spine.

## Attacks already closed or appropriately gated

- Desktop and CLI query different interpretations: AD-1, AD-2, AD-5 and AD-6 bind both; query shapes and tie ordering are explicitly shared downstream decisions.
- Ingestion publishes incomplete data or cleanup removes active inputs: AD-6 constrains visibility/lifetime and AD-9 gates the concrete publication/recovery protocol before dependent implementation.
- Robot signal type coercion across robots: AD-2 now explicitly preserves each robot's field types and requires explicit compatible correspondence.
- Reprocessing destroys user mappings/alignment: AD-3 separates regenerable telemetry from interpretation metadata; precise physical lifecycle remains gated.
- Offline sync silently overwrites conflicting knowledge: AD-8 requires merge-or-flag and deliberately avoids a revision workflow. Exact conflict query behavior is not necessary at this initiative altitude.
- GUI dictates core runtime or cloud becomes mandatory: AD-1 and AD-8 prohibit this dependency.
- Each feature chooses its own storage candidate: AD-9 and the Deferred preamble require a shared decision before production persistence work.

## Scope

Reviewed the full draft spine and reconciled initiative containing R1-R22. No source edits, benchmarks or runtime verification were performed. This review tests consistency of the contract, not implementation readiness.

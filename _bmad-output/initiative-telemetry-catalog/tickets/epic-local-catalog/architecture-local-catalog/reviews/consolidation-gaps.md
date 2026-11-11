# Local catalog consolidation audit

2026-11-10. Read-only review of initiative requirements, authoritative epic index, local epic and draft architecture, parent architecture, DESIGN/EXPERIENCE and implementation-plan. This is a refinement audit, not architecture finalization or runtime validation.

Verdict: the accepted local policies fit the six-epic ownership model. Requirements and a gated story draft can be consolidated now. The opening production tracer is not ready until its shared persistence/query/platform contracts are concrete.

## Correct while consolidating

1. **Do not postpone safe publication to old story 2.5.** The current delivery table says 2.5 implements duplicate identity/publication rules, although 2.1 already publishes real telemetry. LC-5 and LC-10 require serialization, fresh duplicate checks and cross-robot unresolved choices at the first publication. Put the baseline in the tracer and its contract gate; later recovery work extends the batch UX and fault coverage. Consequence otherwise: early stories implement an unsafe protocol that must be replaced.

2. **Give lifecycle implementation an actual slice.** Old 2.8 verifies regeneration and lifecycle support, but 2.1–2.6 do not explicitly implement regeneration, backup/restore or cleanup. LC-8/LC-9 now require usable operations and verification. Add bounded implementation ownership before the cleanup-only refactor and packaging checks. A documented, tested manual backup procedure may be sufficient; the user has not requested a scheduling service, destination integration or backup UI. Later epics extend the same backup scope for their new durable records.

3. **Reconcile stale open decisions.** Initiative Notes still asks for catalog organization/application metadata placement, parent Deferred still calls SQL mutation authority and CPU architectures undecided, and delivery-plan still calls catalog topology open. LC-2, LC-6/7 and accepted platform targets settle these. Keep physical schema, enforcement mechanism, minimum OS/toolchains and process protocol open. Old 4.1's “unrestricted SQL” should mean catalog-wide read-only SQL, not mutation authority.

4. **Qualify LC-5's duplicate shortcut.** “A duplicate discovered there is skipped” should explicitly mean a same-robot content duplicate under LC-10. Cross-robot matches return for explicit resolution. The later LC-10 rule is clear, but the short earlier rule can otherwise be implemented as catalog-wide skipping.

5. **Keep one-file tracer size explicit.** Existing 2.1 spans a fresh production egui/core/CLI/DuckLake integration, native packages on three targets and real-file persistence. It is defensible only as the smallest one-file path after its gates; do not add full multi-format batch UX, lifecycle operations, mappings or saved-analysis persistence to it. If native packaging cannot fit one agent session, split setup/packaging work explicitly without treating the historical GPUI executable as production completion.

## Shared gates before the opening implementation

- A concrete local persistence contract: minimum robot/session/recording/source schema and stable identities; exact-byte duplicate identity representation; retained-original staging and publication/recovery sequence; cross-process publication primitive, bounded contention and uncertain-commit retry; query snapshot ownership and reader-safe reclamation protocol. These need one shared implementation decision, not more user approval of already accepted behavior.
- The raw-query and structured CLI contract: raw row/type/time/provenance shape, precise identifiers/timestamps, shared operation outcomes including unresolved cross-robot choices, read-only enforcement and query lifetime. Analytical sampling, mapping and alignment remain epic 3 extensions.
- Native delivery contract: minimum OS versions, compatible pinned dependencies and SQLite WAL-fix verification, offline extension/runtime packaging, build hosts/runners, a real WPILog fixture with expected results, and agreed verification budgets. Production evidence is still needed on Windows x64, Linux x64 and macOS ARM64.

These should be linked as explicit entry `unknown` gates until resolved. Do not mark the epic build-ready merely because user-facing policies are settled.

## Decisions safely left to their owning stories

- Hoot/REV fixture-specific inference and decoder details, format-supported sudden-power-loss endings, cross-robot choice controls and grouping UX. No live-recording detection, stability timer or changing-file deferral is needed.
- Archive paths, safe cleanup scheduling, explicit deletion semantics, backup format/destination/procedure, restore/version compatibility and upgrade/diagnostic details before lifecycle implementation. Do not require all these before the one-file tracer if its identity/publication contract already protects later work.
- Knowledge/saved-analysis/history record schemas and interfaces belong to epics 4–5. Their placement in DuckLake is settled; do not implement their features in epic 2 merely to prove storage placement.
- Cloud catalog/provider/transport, promotion/reconciliation, shared permissions and browser analysis hosting remain required epics 6–7. The 10 GB target is neither an offline capacity limit nor a reason to add cloud machinery now.

The active epic chain has no circular dependency. No new epic split is justified by the accepted policies alone. Missing leaf stories are not defects while the epic remains in refinement.

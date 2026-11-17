# Readable SQL contract

Adopted for planning on 2026-11-16 from research-readable-sql/research-readable-sql.md and the user's request to prioritize readable SQL. This supplements the existing interpretation contract; it does not claim implemented views or authorize production changes. Initiative R32 / Epic 3 R7 owns this increment. Research code evidence is pinned to fe88d30, not an acceptance run.

## Direct-attachment extension, 2026-11-16

[external-ducklake-contract.md](external-ducklake-contract.md) governs new R33 / Epic 3 R8 work in 3.13–3.16 and the remaining 3.10–3.12 acceptance. It supersedes per-query-only publication for that increment: views and their full dependencies must persist in DuckLake and support read-only fresh external clients. The snapshot-local delivery and registration measurements below remain the historical scope of built 3.8 and active 3.9; neither story or plan is reopened. Existing naming, task and semantic guarantees remain binding. No external support is claimed before lifecycle/upgrade acceptance.

## Published interface

Use native DuckDB `observations.<robot_key>` for raw observations and `signals.<robot_key>` for analytical samples. Register ordinary projections over the existing raw/analytical relations in each query snapshot, including their dependencies. No custom name resolver, SQL rewrite language, materialized telemetry copy, universal wide relation or per-session view fleet. Existing read-only SQL validation remains binding. Clients consume published identifiers, never derive them from display names.

Core discovery is the single authority for exact relation/column spellings, types, original field paths, source bindings, display labels, stable keys, aliases, raw/analytical semantics, time units, null behavior, alignment limitations and advanced provenance access. Desktop, CLI and both agent packages use it. Preserve existing discovery fields and their meanings; new fields are additive. `SELECT *` on legacy relations keeps its existing columns and order.

Public metadata reserves `robot_key`, `robot_name`, `session_key`, `session_name`, `source_key`, `source_time_us`, `source_sequence` and, on analytical views, `session_time_us`. These use existing encodings: keys/labels are text, times/sequences retain legacy integer precision and nullability. Labels agree with the catalog's displayed title, including derived match titles, rather than blindly copying the stored session name. Metadata joins are one-to-one and never multiply events. Detailed IDs, continuity and value origins stay available through unchanged advanced relations and discovery.

## Stable names

Robot keys are library-unique; session keys are unique within their robot; source keys are unique within their session. Allocate once from meaningful names, season/event context, filenames or original field paths and persist before publication. Normalize case consistently with DuckDB case-insensitive identifiers; choose meaningful qualifiers before a persisted numeric suffix. Empty/non-ASCII-only normalized names need a readable type-based fallback, not a UUID. The implementation plan records the precise normalization algorithm and deterministic upgrade allocation order before persistence work; observable stability and collision rules here cannot change.

Reserve names case-insensitively across active aliases and retired names in each scope. Include metadata, canonical signals, aliases and provenance names in collision validation. Quote identifiers and escape literals centrally, including embedded double quotes/apostrophes, punctuation, SQL keywords and injection-shaped input. Never depend on DuckDB automatic duplicate-column suffixing.

A display rename changes the label only. Stable keys, relations and field aliases do not change on rename, restart, re-import, unrelated import or regeneration. Session and source predicate keys are immutable: this increment offers no edit that replaces their scalar key values. Robot relation names and field column names may gain a new preferred query name through the shared mutation operation, retaining the prior relation/column as a direct native alias to the same identity; no alias chains. The canonical robot_key also remains immutable. This preserves old equality predicates without duplicating rows or rewriting SQL. Reject stale or conflicting edits atomically. Deleted identities leave reserved names, which can never point to another identity. Missing/deleted targets fail explicitly or follow documented deleted-data behavior, never silently retarget. New query-name editing UI is not required; a shared CLI operation and discovery of aliases suffice.

Display-label predicates intentionally match all equal labels. Discovery shows every matching candidate with robot/season/session/source context and stable keys. Exact generated SQL uses keys. Old display-label predicates may stop matching after renames; key-based queries continue. This guarantee does not preserve aliases deliberately removed by existing mapping operations or reproduce old snapshot rows on rerun.

Raw field aliases name individual field identities derived from original paths, preserving same-path but distinct fields, types and sources. They do not imply equivalence and do not coalesce observations. Analytical views reuse explicit canonical signal names/aliases. Conflicting names receive an explicit, discoverable qualified public alternative; existing mapped analytical columns are not renamed. Unit/type/meaning incompatibility remains rejected even with assert_equivalent. Unknown compatibility still requires the existing explicit equivalence decision. Same spelling on different robots never merges or coerces fields; compare compatible projections explicitly with UNION ALL and both robot/session keys.

## Persistence, snapshots and recovery

Use existing durable catalog transactions and upgrade mechanisms for the name registry, including existing libraries. Allocate and publish names atomically with their identities; prevent competing imports/renames from allocating the same scoped name. Failed or interrupted upgrade/allocation publishes neither partial names nor partially usable views. Older unsupported readers fail under the existing version contract. Backup/restore includes keys, aliases and reservations; regeneration preserves them without external original paths. Analysis queries stay read-only and do not silently migrate a library.

A running query captures labels, keys, view definitions, mappings, alignment and telemetry in one starting snapshot. New commits appear only on subsequent queries. Cancellation releases registrations/readers through the existing lifecycle. A stale discovery binding fails with refresh/retry guidance, never substitutes another field or silently widens selection.

## Four task acceptance matrix

All ordinary generated/copied examples must use meaningful FROM and column names, explicit projections and readable exact predicates. Forbid UUID literals, robot_<hex>, f_<id>, _hs_ columns, catalog joins and SELECT * in these ordinary templates. Advanced provenance SQL is exempt. Snapshot assertions must inspect actual emitted SQL, not a hand-authored example. Also inspect the rendered editor and copied text; both must preserve the same executable SQL.

| Task | Expected visible SQL and semantics | Correctness oracle |
|---|---|---|
| Inspect one signal | Raw observations view; source_time_us, readable field, exact session_key and source_key, IS NOT NULL, source_sequence order | Same non-null samples as legacy exact-source preview; a full-history example omits IS NOT NULL |
| Select one session | Explicit readable fields/time/context; exact session_key; raw versus analytical choice is explicit | Same selected membership, values, nulls and multiplicity; duplicate labels do not select a different session |
| Compare two sessions | signals view, session_key IN (...), explicit signal aggregate grouped by session_key | Same analytical rows and sample-row average as legacy query; never call it a time-weighted mean |
| Query across a field rename | One explicitly mapped signal across old/new sessions, session_key/time projection | Same values and origins as existing mapping oracle; incompatible fields remain distinct/rejected |

An unfamiliar human reviewer identifies robot, sessions, signal and raw-versus-carried semantics from SQL plus discovery without translating opaque IDs. Record their answers and any correction. A native action remains adjacent to the affected item, using standard egui controls in the current Catalog/SQL layout; use short labels such as Raw samples and Analytical samples. Selection alone never changes or runs SQL. Preparing a draft protects unsaved edits; missing fields, errors, cancellation, limits and Previous result behavior remain truthful. The four tasks must be available as generated or copyable executable examples through discovery/current actions; no new chart/workspace UI.

Both Claude Code and Codex discover published names in fresh headless conversations, resolve ambiguous labels explicitly, execute bounded queries and report their actual SQL/results/context. They retain existing null-history, alignment, attribution and truncation guidance. Packaged skills match repository guidance. Reports retain executed SQL and typed result semantics; history read/export/rerun never rewrites SQL. Explicit rerun creates a new linked execution against current inputs. Requested context flags remain metadata, never hidden predicates.

## Correctness and cost evidence

Use tiny existing WPILog/Hoot/mapping/interpretation fixtures and independent expected-row manifests. Compare readable and legacy results for exact values, integer/list encodings, types, nulls, row multiplicity, session/source selection and ordering when specified. Cover duplicate labels, case/reserved/quote collisions, concurrent allocation, same-path fields, incompatible robot types/units/meaning, repeated/equal-time events, reset segments, unknown alignment, ambiguous origins and unsupported decoder signals. No synthetic value, guessed zero or additional carry is allowed.

Before choosing registration strategy, record equivalent-query EXPLAIN ANALYZE, preparation wall time, scan volume and peak memory on one session, several sessions, wide schema and many robots. Separate view preparation from query execution; report measurements unavailable from the engine honestly and use a documented alternative. Record baseline, source/build, fixture sizes and chosen strategy with rationale. No numeric improvement or latency budget is asserted by research. A strategy cannot be accepted without comparative measurements; if growth makes ordinary registration impractical, use native binding/registration improvements or escalate a concrete follow-up rather than invent a SQL language. This acceptance requires measured bounded behavior, not a promised speedup.

One Cargo coordinator runs affected Windows checks sequentially, with bounded independent fixture parallelism and isolated timing-sensitive cancellation checks. Preserve exact commands, tested source state, actual test counts and output. Reuse unchanged evidence, rerun affected behavior/callers after fixes, then required broader checks. Linux/macOS definitions stay portable; runtime/packaging checks remain release preparation, not a new development gate.

## Ownership and scheduling

3.8 owns names, upgrade/lifecycle, shared raw discovery and the CLI tracer. 3.9 owns analytical projection and performance evidence. 3.10 owns desktop/CLI/agent adoption, concurrent-name integration and history/report compatibility tests. 3.11 is cleanup only. 3.12 packages and runs installed human and both-agent acceptance. Existing 3.7 acceptance remains a separate prerequisite, never satisfied by research or text assertions. Existing 5.6 done status is preserved; new readability regression evidence belongs here.

The diagnostics plan's robot/session SQL gap is closed by these actionable tickets. 3.1–3.5 remain evidence of the engine, not proof of readable SQL; 3.6/3.7 and all Epic 5 plans remain unchanged. Native charts/saved workspace, cloud, drift correction, fuzzy equivalence, schema taxonomy and general notebook tooling remain outside this increment.

Sources: ../../research-readable-sql/research-readable-sql.md (recommended interface, consumers, sequence); interpretation-contract.md (unchanged analytical semantics); ../../ux-telemetry-catalog/DESIGN.md and EXPERIENCE.md (current controls and explicit SQL behavior). The initiative's architecture and local-catalog contracts remain inherited.

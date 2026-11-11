# Cloud update technology reality check

Reviewed 2026-11-09 against the spine containing AD-1 through AD-10 and R23/R24.

**Verdict: pass; no blocking technology claims.** This is a documentation reality check, not runtime verification or storage adoption.

- AD-8 specifies analyst-local initial query execution and distinguishes later hosted analysis execution. It does not assert that object storage provides query compute or offline access to uncached inputs.
- AD-9 and Deferred retain DuckLake/plain Parquet as candidates. The new text correctly requires a separate SQL catalog in a DuckLake evaluation and does not promote local SQLite screening into proof of shared remote topology. Official documentation shows object-store data paths and catalog choices separately. [Connecting](https://ducklake.select/docs/stable/duckdb/usage/connecting), [Catalog selection](https://ducklake.select/docs/stable/duckdb/usage/choosing_a_catalog_database)
- Marimo remains a candidate. The spine requires feasibility validation rather than asserting native embedding works. Documentation supports hosted edit/app servers, SQL/custom DuckDB connections and webpage embedding; none establishes a production egui integration. [Deployment](https://docs.marimo.io/guides/deploying/), [SQL](https://docs.marimo.io/guides/working_with_data/sql/), [Embedding](https://docs.marimo.io/guides/publishing/embedding/)
- Egui/eframe/egui_plot direction is inherited from the accepted ADR. No new dependency pins are adopted. Research observed current eframe and Wry API documentation, but the spine does not bind Wry or make compatibility claims.
- AD-10 appropriately gates the semantic adapter contract; it does not infer that a generic database connection automatically preserves Hawk Scope alignment, mapping, continuity or snapshots.

Nonblocking implementation note: a Wry child webview is supported on Windows/macOS/Linux X11, while Wayland requires a different GTK integration route. Preserve a browser-launch option until a cross-platform spike establishes the benefit of embedding. This detail belongs in the companion research, not an initiative invariant. [Wry](https://docs.rs/wry/latest/wry/)

Companion: [Marimo embedding research](../research-marimo-embedding.md). No changes to the spine requested by this lens.

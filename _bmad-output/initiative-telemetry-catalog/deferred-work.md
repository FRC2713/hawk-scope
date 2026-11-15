- source_plan: plan-reset-incompatible-library.md
  summary: After initial development, implement transactional forward metadata migrations instead of requiring library deletion or reimport after metadata extensions.
  evidence: Schema 2 through 5 retain typed-payload layout 1. Separate telemetry backfills from metadata migration, allow pending derived analysis without blocking raw browsing, preserve organization, and verify interruption/retry on small fixtures. Backward migrations are optional; the delete action is a temporary development escape hatch.

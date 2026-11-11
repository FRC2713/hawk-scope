# Cloud follow-on adversarial review

Date: 2026-11-09

Verdict: Pass at initiative altitude. No critical or high divergence found in the cloud/sharing update. The deferred contracts are explicit implementation gates, so they cannot be interpreted as permission for independent features to choose incompatible behavior.

## Attacks tested

| Independently built features | Result |
| --- | --- |
| Cloud adapter requires a remote query service; desktop assumes analyst-local execution | AD-8 fixes initial shared-data query execution on analyst machines and separates hosted interactive-analysis execution. A mandatory remote service for local querying would violate AD-8. |
| Notebook independently implements rename and forward-fill rules; desktop uses core semantics | AD-10 binds the notebook to AD-1–AD-6 and requires an integration contract before adapter implementation. The independent interpretation is noncompliant. |
| Storage deletes files while a remote analyst is querying; analyst pins only a catalog entry | AD-6 preserves query inputs for their lifetime. Shared catalog authority/concurrent writers and storage cleanup protocols are gated before implementation. A local-only retention mechanism cannot be assumed sufficient for R23. |
| Sharing producer publishes a chart; recipient implements copying executable analysis | AD-10 requires browser reading, interaction, and copy/extend behavior. The screenshot-only producer fails the stated workflow. Exact copy/provenance format is gated before R24. |
| Different notebook cells use changed input revisions while a shared report claims an original result | The spine only promises per-query starting views, not a transaction across a whole notebook. It explicitly gates analysis provenance, retention and rerun guarantees and requires distinguishing original results from reruns. This is an unresolved downstream contract, not an unstated guarantee. |
| Cloud implementation treats S3 files as the complete DuckLake state; local implementation uses its SQL catalog | Deferred cloud evaluation expressly requires the separate SQL catalog; evidence obligations require catalog reads rather than globbing DuckLake files. Neither topology is selected. |

## Nonblocking clarification

The storage adoption decision should explicitly assess the feasibility of required R23/R24 follow-on capabilities when selecting the first local backend. Currently this obligation is visible in the cloud-integration deferred row, whose deadline is before R23 implementation. Moving or repeating the feasibility assessment at the earlier production-storage adoption gate would reduce the chance of local implementation proceeding with an expensive future incompatibility. This is a timing clarification, not a request to implement cloud support in the first release or to select a provider now.

No technology selection or implementation was performed in this review.

# Changelog

## 0.2.0 - 2026-11-28

- Adds separate buyer and vendor accounts with server-side sessions and private vendor bids.
- Lets buyers set published scoring weights when creating a request; vendors can inspect the criteria before bidding.
- Protects awards from what-if weights and held-bid overrides, and shares the buyer's award rationale with participating vendors.
- Ships a Windows x64 runnable archive for the buyer/vendor marketplace MVP. Data is fictional; this is not a production procurement system.

## 0.1.0 - 2026-11-28

- First public release of the local-first Rust procurement demo.
- Includes buyer and vendor demo flows, sealed-bid redaction, weighted scoring, review flags, award confirmation, and audit events.
- Ships a Windows x64 runnable archive. See [release notes](docs/RELEASE_NOTES.md) and [run instructions](docs/RUNNING.md).
- All data is fictional. The application is not production-ready and has no real authentication.

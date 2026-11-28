# BidForge contributor guide

## Verified project facts
- The application is a Rust HTTP server with a small static browser client.
- Domain rules live in `src/domain.rs`; SQLite access and demo data live in `src/store.rs`; HTTP handlers live in `src/web.rs`.
- `cargo run` starts the app; `cargo test` runs the Rust test targets (currently unit tests).
- The app is a demo: its buyer/vendor role switch is not authentication.

## Working rules
- Keep scoring and anomaly detection deterministic and independent from HTTP and storage.
- Store money as integer paise; validate conversions at input boundaries.
- Enforce bid deadlines and buyer redaction on the server.
- Use fictional data only. Do not add real credentials, employer code, or customer data.
- Avoid dependencies without a concrete need; run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` before release.

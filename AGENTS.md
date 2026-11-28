# BidForge contributor guide

## Verified project facts
- The application is a Rust HTTP server with a small static browser client.
- Domain rules live in `src/domain.rs`; SQLite access and demo data live in `src/store.rs`; HTTP handlers live in `src/web.rs`.
- `cargo run` starts the app; `cargo test` runs the Rust test targets (currently unit tests).
- `scripts/package-windows-release.cmd` builds the Windows release archive under ignored `dist/`.
- `BIDFORGE_HOST` defaults to `127.0.0.1`; `PORT` defaults to `3000`; `BIDFORGE_DB` defaults to `data/bidforge.sqlite3`.
- Render UAT uses `render.yaml`, persistent SQLite storage, and shared HTTP Basic credentials from `BIDFORGE_UAT_USER` / `BIDFORGE_UAT_PASSWORD`.
- The in-app buyer/vendor role switch remains a demo selector, not user identity or authorization.

## Working rules
- Keep scoring and anomaly detection deterministic and independent from HTTP and storage.
- Store money as integer paise; validate conversions at input boundaries.
- Enforce bid deadlines and buyer redaction on the server.
- Use fictional data only. Do not add real credentials, employer code, or customer data.
- Avoid dependencies without a concrete need; run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all-targets` before release.

# BidForge contributor guide

## Verified project facts
- BidForge is a Rust/Axum HTTP application with a static HTML, CSS, and JavaScript client and SQLite storage.
- `src/auth.rs` implements PBKDF2 password hashes and server-side sessions; HTTP authorization and request validation are in `src/web.rs`.
- Domain scoring and review flags are in `src/domain.rs`; SQLite schema, migrations, seed data, and queries are in `src/store.rs`.
- `cargo run` starts the app on `127.0.0.1:3000`; `PORT`, `BIDFORGE_HOST`, and `BIDFORGE_DB` configure the port, bind address, and database path.
- Render's free preview is defined in `render.yaml`, uses generated shared HTTP Basic credentials, and stores its database under `/tmp`; records may reset.

## Working rules
- Enforce buyer ownership and role authorization on the server; never trust a client-selected role as identity.
- Keep bid prices private from buyers until the request closes and from other vendors at all times.
- Keep scoring deterministic and independent from HTTP and storage. Store money in integer paise and validate conversions at input boundaries.
- Use fictional data only. Never add credentials, employer code, or customer data.
- Do not describe the UAT app as production-ready or imply free hosting is durable. There is no email verification or account recovery.
- Before release, run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --all-targets`.

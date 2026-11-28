# BidForge

**Sealed bids. Clear decisions.** BidForge is a buyer-and-vendor sourcing workspace. Buyers create sourcing requests (RFQs); vendors create accounts and submit private offers; the buyer closes the request, reviews a weighted comparison, and records an award with an audit event.

[![Rust checks](https://github.com/SMKehTDOG2335/bidforge/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SMKehTDOG2335/bidforge/actions/workflows/ci.yml)
[![License: All rights reserved](https://img.shields.io/badge/license-All%20rights%20reserved-8a3b2e)](LICENSE)

## What the app does

BidForge gives a business a shared, structured path from a purchasing need to a documented supplier decision:

1. A buyer registers, describes the requirement, adds priced line items, sets budget, delivery expectations, and a closing window, then publishes it.
2. Vendors register independently, browse open requests, and submit or update their offer before the close. Only that vendor can inspect its own price while offers are sealed.
3. The buyer sees that a bid arrived but not its unit prices or totals until closing. The buyer who owns the request can close it, inspect the ranked comparison and review flags, then record an award.
4. The buyer records a short award rationale that vendors who bid can read after the decision; sensitive award price details remain private to vendors. The app keeps an audit trail for key sourcing actions.

The score is a decision aid, not an automatic purchasing decision. Price, delivery, supplier history, and terms are scored using the published request weights. Outliers, budget overruns, delivery misses, GST mismatches, and similar offers can be flagged for human review. A similar-bid flag is not proof of collusion.

The initial customer hypothesis is repeat, line-item sourcing for small businesses and MSMEs, where supplier coordination and quote comparison can be costly. See the sourced [business problem and validation plan](docs/BUSINESS_PROBLEM.md); this is a hypothesis to validate with buyers and vendors, not a claim that BidForge has proven market demand.

**For the buying business:** less quote chasing across email and spreadsheets, a consistent comparison, and a traceable reason for the award. **For vendors:** one clear brief and a private offer process. **For the business's customers:** a potential indirect benefit through more reliable sourcing and faster purchasing; BidForge does not sell to or serve those end customers directly.

## Current scope and limitations

This is an MVP/UAT application, not a production procurement system. Accounts are local to one SQLite database; there is no email verification, password recovery, MFA, organization or tenant administration, payment, contract signing, shipping, or customer portal. Award rationale is shared with participants; private, vendor-specific coaching is not available. The first registered account is not identity-verified. Keep all data fictional. Free Render hosting uses an ephemeral filesystem, can sleep, and can reset stored data. Do not rely on it for durable records.

The public `main` branch and v0.1.0 release represent the earlier fictional-data demo with a buyer/vendor demo selector. The authenticated buyer/vendor marketplace is available on `codex/multiplayer-mvp` and in the v0.2.0 runnable release. It has not been merged to `main` or deployed to the Render UAT service; that live service still runs the earlier demo.

## Run the current source

Requirements: Rust 1.89 or newer.

```sh
cargo run
```

Open [http://127.0.0.1:3000](http://127.0.0.1:3000), create a buyer or vendor account, and use a fictional email address. Registration does not send email. Passwords must be at least 12 characters. A buyer and vendor need separate accounts; choose the account role at registration. The app seeds fictional example RFQs, which are read-only examples.

| Environment variable | Default | Purpose |
|---|---|---|
| `PORT` | `3000` | HTTP port |
| `BIDFORGE_HOST` | `127.0.0.1` | Bind address; loopback is the safe local default |
| `BIDFORGE_DB` | `data/bidforge.sqlite3` | SQLite database path |

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

The integration-style HTTP test covers independent registration, request ownership, vendor bid isolation, buyer price redaction while sealed, closing, evaluation, and award. GitHub Actions runs formatting, Clippy, and tests on pushes and pull requests.

## Architecture

```mermaid
flowchart LR
  Browser[Static HTML, CSS, JavaScript] --> API[Axum HTTP API]
  API --> Auth[Password and server-side sessions]
  API --> Domain[Deterministic scoring and review flags]
  API --> Store[SQLite accounts, RFQs, bids, and audit]
```

| Area | Location |
|---|---|
| Password hashing and sessions | `src/auth.rs` |
| Domain types, scoring, and anomaly rules | `src/domain.rs` |
| SQLite schema, migrations, seed data, and queries | `src/store.rs` |
| HTTP routes, validation, ownership, and response shaping | `src/web.rs` |
| Startup and local server configuration | `src/main.rs` |
| Browser interface | `static/` |
| Challenge plan and evidence | `docs/PLAN.md`, `docs/EVIDENCE.md` |

## UAT deployment

The [Render Blueprint](render.yaml) is free and protects the preview with generated shared HTTP Basic credentials. That gate is separate from the buyer/vendor accounts inside BidForge. The configured database path is `/tmp/bidforge.sqlite3`; Render free instances can sleep and their filesystem is ephemeral. See [UAT and local run notes](docs/RUNNING.md). The current live UAT is still the earlier `main` build until the multiplayer branch is reviewed and deployed.

The [Windows release workflow](.github/workflows/release.yml) builds and attaches the runnable ZIP and SHA-256 checksum to a GitHub Release when a `v*` tag is pushed. The marketplace release is [v0.2.0](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.2.0); it can be run locally but is not a hosted multi-user URL.

## Challenge submission

- **GitHub repository:** [SMKehTDOG2335/bidforge](https://github.com/SMKehTDOG2335/bidforge)
- **Codex evidence pack:** [docs/EVIDENCE.md](https://github.com/SMKehTDOG2335/bidforge/blob/codex/multiplayer-mvp/docs/EVIDENCE.md)
- **Runnable marketplace release:** [Windows x64 v0.2.0](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.2.0)
- **Earlier demo:** [Windows x64 v0.1.0](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.1.0)

## License

All rights are reserved by **SMKehTDOG2335**; this is not an open-source license. Public repository visibility does not grant reuse rights and GitHub's platform terms still permit viewing and forking. See [LICENSE](LICENSE) and [third-party notices](THIRD-PARTY-NOTICES.md).

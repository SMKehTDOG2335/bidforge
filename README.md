# BidForge

**Sealed bids. Clear decisions.** BidForge is a Rust procurement demo that keeps vendor prices private until a request closes, compares eligible offers with visible scoring rules, and records award decisions in an audit trail.

[![Rust checks](https://github.com/SMKehTDOG2335/bidforge/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SMKehTDOG2335/bidforge/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/SMKehTDOG2335/bidforge)](https://github.com/SMKehTDOG2335/bidforge/releases/latest)
[![License: All rights reserved](https://img.shields.io/badge/license-All%20rights%20reserved-8a3b2e)](LICENSE)

**Try it:** [Download the Windows x64 runnable release](https://github.com/SMKehTDOG2335/bidforge/releases/latest/download/bidforge-windows-x86_64.zip) · [Run from source](#run-from-source) · [Challenge evidence pack](docs/EVIDENCE.md)

## Why BidForge

Supplier quotes often arrive in separate spreadsheets and messages. That makes it easy to expose prices too early, miss tax or delivery issues, and lose the reasoning behind an award. BidForge demonstrates a small, reviewable workflow: receive sealed offers, apply deterministic criteria, surface risk signals, and preserve an audit record.

## Demo walkthrough

The seed data is fictional and is created automatically on first launch.

1. Open the closed **Laptop refresh for new starters** request as the buyer to see ranked bids, score breakdowns, and quote checks.
2. Move the price weight on the evaluation panel to see rankings recalculate.
3. Review the similar-bid warning. It is a signal for human review, not proof of collusion.
4. Try the open **Acoustic panels for studio** request as a vendor. Submit or update a quote; the buyer response omits unit prices until the request closes.
5. Close the request early in the demo, then review the evaluation and audit event.

The buyer/vendor switch is a **demo control, not user identity or authorization**. Do not use BidForge for real procurement or confidential data. Networked UAT must use the shared HTTP Basic gate described below.

## What works

- Buyer dashboard with open, closed, and draft sample requests.
- Vendor quote submission and editing before a request closes.
- Server-side redaction of bid prices from buyer-facing responses while bids are sealed.
- Deterministic weighted scoring for price, delivery, quality, reliability, and payment/warranty terms.
- Review flags for low and high outliers, budget overruns, delivery misses, GST mismatches, and near-identical bids.
- Explicit buyer confirmation by vendor name before awarding a bid with a critical flag.
- Atomic request close and award updates with corresponding audit entries.
- Print-friendly evaluation and award view.

## Run a release

Download and extract the [latest Windows x64 release](https://github.com/SMKehTDOG2335/bidforge/releases/latest/download/bidforge-windows-x86_64.zip). In the extracted folder, start `bidforge.exe`, then open [http://127.0.0.1:3000](http://127.0.0.1:3000). Keep the console open while using the app; press **Ctrl+C** there to stop it.

The release does not require Rust. It writes its fictional demo database to `data/bidforge.sqlite3` under its working directory. Full release instructions are in [docs/RUNNING.md](docs/RUNNING.md).

## UAT

The [Render Blueprint](render.yaml) provisions a protected UAT service with generated shared Basic credentials and a persistent SQLite disk. See [the UAT deployment instructions](docs/RUNNING.md#render-uat-deployment). UAT is for fictional data and workflow feedback only: Basic authentication is a shared preview gate, while the in-app buyer/vendor switch is still a demo role selector. This is not production identity or organization isolation.

## Run from source

Requirements: Rust 1.89 or newer.

```sh
cargo run
```

Open [http://127.0.0.1:3000](http://127.0.0.1:3000). The app seeds fictional sample data when the SQLite database is empty.

| Environment variable | Default | Purpose |
|---|---|---|
| `PORT` | `3000` | HTTP port |
| `BIDFORGE_HOST` | `127.0.0.1` | Bind address. Keep the default; the demo has no authentication. |
| `BIDFORGE_DB` | `data/bidforge.sqlite3` | SQLite database path |

## Scoring and review rules

Each criterion is scored from 0 to 100; buyer weights must total 100.

| Criterion | Rule |
|---|---|
| Price | Lowest eligible gross total receives 100; other bids are scored relative to it. |
| Delivery | Fastest qualifying delivery receives 100; a delivery beyond the request limit receives 0. |
| Quality | Vendor rating scaled from 0–5 to 0–100. |
| Reliability | Historical on-time rate scaled from 0–1 to 0–100. |
| Terms | Payment days and warranty months contribute to a capped score. |

A complete bid above 125% of budget is disqualified. A bid below 65% of the median is held for review and can be explicitly included in a what-if ranking. Similar-bid detection flags totals within 0.5% when at least 80% of line prices match exactly. A flag does not establish wrongdoing; it requires human review. Money is stored in integer paise.

## Architecture

```mermaid
flowchart LR
  Browser[Static HTML, CSS, JavaScript] --> API[Axum HTTP API]
  API --> Domain[Pure Rust scoring and anomaly rules]
  API --> Store[SQLite persistence and fictional seed data]
```

| Area | Location |
|---|---|
| Domain types, scoring, and anomaly rules | `src/domain.rs` |
| SQLite schema, seed data, and queries | `src/store.rs` |
| HTTP routes, validation, role-aware responses | `src/web.rs` |
| Startup and local server configuration | `src/main.rs` |
| Browser interface | `static/` |
| Challenge plan and evidence | `docs/PLAN.md`, `docs/EVIDENCE.md` |

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

GitHub Actions runs these checks on pushes and pull requests. See the [workflow](.github/workflows/ci.yml) and [recent runs](https://github.com/SMKehTDOG2335/bidforge/actions).

## Project policies

- [Security policy](SECURITY.md): scope and responsible reporting.
- [Contributing guide](CONTRIBUTING.md): issue and code contribution expectations.
- [Bug report](https://github.com/SMKehTDOG2335/bidforge/issues/new?template=bug_report.yml) and [feature request](https://github.com/SMKehTDOG2335/bidforge/issues/new?template=feature_request.yml) forms.

## Scope and next steps

This is a local-first demonstration, not a production procurement system. It has no real identity boundary, organization isolation, RFQ creation flow, hosted database, or AI quote import. Quote text is not sent to an external model. The [plan](docs/PLAN.md) records follow-up work.

## Challenge submission

- **GitHub repository:** [SMKehTDOG2335/bidforge](https://github.com/SMKehTDOG2335/bidforge)
- **Codex evidence pack:** [docs/EVIDENCE.md](docs/EVIDENCE.md)
- **Runnable release:** [Windows x64 download](https://github.com/SMKehTDOG2335/bidforge/releases/latest/download/bidforge-windows-x86_64.zip)

## License

All rights are reserved by **SMKehTDOG2335**; this is not an open-source license. GitHub's platform terms still allow users to view and fork public repository content, so public visibility cannot provide exclusive access. See [LICENSE](LICENSE), [GitHub's licensing guidance](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository), and the [GitHub Terms of Service](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service).

The binary release contains third-party Rust crates under their own licenses; see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) for the locked dependency inventory.

# BidForge

**Sealed bids. Clear decisions.** BidForge is a small procurement demo that keeps vendor prices hidden until a request closes, ranks eligible quotes with visible scoring rules, and records awards in an audit trail.

Public repository: [github.com/SMKehTDOG2335/bidforge](https://github.com/SMKehTDOG2335/bidforge).

This repository is an original Rust implementation informed by the BidForge workshop kit and by the behavior-first testing idea in [Rust Anything](https://github.com/erkamyaman/rust-anything). It does not contain the kit's stack or its source files.

## Run locally

Requirements: Rust 1.89 or newer.

```sh
cargo run
```

Open [http://localhost:3000](http://localhost:3000). The app creates a local SQLite database at `data/bidforge.sqlite3` and loads fictional demo vendors and requests on first run. Set `PORT` to change the port, or `BIDFORGE_DB` to choose another database path.

Choose **Buyer view** or **Vendor view** in the header to explore the demo. The role switch is a convenience for demonstrations; it is not authentication. Do not use this application for real bids or confidential procurement.

## Checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

The GitHub Actions workflow runs the same checks for pushes and pull requests.

## What works in this build

- Buyer dashboard, request list, fictional vendors, and audit activity.
- Vendor quote submission and editing while a request is open.
- Server-side bid redaction until the request is closed.
- Deterministic weighted scoring, outlier/tax/delivery flags, suspicious near-identical bid warnings, and a plain-language winner explanation.
- Live price-weight adjustment and ranking refresh.
- Award action with audit snapshot and a print-friendly browser view.

All examples use fictional names, values, and IDs. No API keys or external model calls are used by the application. Scoring is deterministic Rust code.

## How scoring works

Each criterion produces a score from 0 to 100: relative gross price, delivery against the requested lead time, vendor rating, on-time history, and offered payment/warranty terms. Buyer weights must total 100. A complete bid above 125% of budget is disqualified; a bid below 65% of the median is held for review. GST mismatch, delivery misses, budget overruns, price outliers, and close totals with at least 80% identical line prices are surfaced as separate checks. A similar-bid warning is a review signal, not proof of collusion. A critical check requires explicit vendor-name confirmation before award.

Money is stored as integer paise. The scoring rules are pure functions in `src/domain.rs`; SQLite and HTTP code call those rules without changing them.

## Architecture

```mermaid
flowchart LR
  Browser[Browser UI<br/>static HTML, CSS, JavaScript] --> API[Axum HTTP API]
  API --> Domain[Pure Rust scoring<br/>and anomaly rules]
  API --> Store[SQLite store]
  Store --> Data[(Fictional demo data)]
```

## Challenge evidence

See [docs/EVIDENCE.md](docs/EVIDENCE.md) for the eight-stage lifecycle, capabilities used, model use, and remaining publication steps. See [AGENTS.md](AGENTS.md) for verified contributor guidance.

## License

All rights are reserved by `SMKehTDOG2335`; this is not an open-source license. The repository is public for viewing. GitHub's Terms of Service still grant GitHub users platform permissions to view and fork public repositories, so a public GitHub repository cannot make its content exclusively accessible to one person. See [LICENSE](LICENSE) and [GitHub's licensing guidance](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository).

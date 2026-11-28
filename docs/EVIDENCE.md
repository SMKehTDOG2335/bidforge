# One-Month Challenge Evidence Pack

Project: **BidForge - sealed-bid procurement demo**  
Challenge start: **28 November 2026**  
Repository owner: **SMKehTDOG2335**

## Lifecycle stages

| Stage | Evidence | State |
|---|---|---|
| Understand | The supplied BidForge kit was treated as product reference. The open workspace repository had no commits or remotes; the new project was started in a separate repository. | Complete |
| Plan | [PLAN.md](PLAN.md) records the problem, first product slice, implementation choices, and later work. | Complete |
| Build | Native Rust scoring, SQLite demo storage, Axum HTTP routes, and a static browser UI are implemented. The closed demo RFQ includes a planted similar-bid case that triggers a buyer confirmation before award. | Complete |
| Test | Formatting, all 13 unit tests, and Clippy passed locally. Tests cover sealed-bid redaction, scoring, similarity thresholds, award-critical flags, and fictional seed data. Browser UI navigation was attempted but the browser environment could not reach the host loopback port. | Complete with UI limitation |
| Review | Read-only final review of the diff found and fixed non-atomic close/award audit writes and silent scoring-weight fallback. Final diff was reviewed after fixes. | Complete |
| Document | README, this evidence pack, AGENTS.md, plan, and architecture notes describe actual code and setup. | Complete |
| Ship | Public repository [SMKehTDOG2335/bidforge](https://github.com/SMKehTDOG2335/bidforge) is created and `main` is pushed. GitHub reports visibility `PUBLIC`; Issues are enabled. The app is runnable locally using `cargo run`; no hosted app URL is configured. | Complete |
| Automate | `.github/workflows/ci.yml` runs formatting, Clippy, and tests on pushes and pull requests. [GitHub Actions run 46141305663](https://github.com/SMKehTDOG2335/bidforge/actions/runs/46141305663) passed on the pushed `main` commit. | Complete |

## Capabilities and models used

- **Coding assistant:** Codex, GPT-6.
- **Application model:** None. The app makes no LLM or external API calls; scoring and quote checks are deterministic Rust code.
- **Tools:** local shell and Git, Rust/Cargo, the six requested skill instructions, GitHub repository read access, and agent-browser for attempted local UI inspection.
- **Reference:** The supplied BidForge prep kit defines the procurement problem and scoring behavior. This build implements sealed bids, explainable scoring, outlier/tax/delivery checks, similar-bid warnings, and award confirmation. Quote-text AI import is deferred until a model provider and safe review/data flow are chosen.
- [Rust Anything](https://github.com/erkamyaman/rust-anything) demonstrates behavior-parity tests for Rust migrations. BidForge uses regression tests for scoring, anomaly thresholds, and bid redaction; it did not install or run that tool because there was no pre-existing implementation to port.
- **Privacy:** seed vendors, requests, and quotes are fictional; no credentials are stored in the repository.

## Verified results

- `cargo fmt --all -- --check` - passed.
- `cargo test --all-targets` - passed: 13 passed, 0 failed; binary target had 0 tests.
- `cargo clippy --all-targets -- -D warnings` - passed.
- [Remote GitHub Actions run 46141305663](https://github.com/SMKehTDOG2335/bidforge/actions/runs/46141305663) - passed (`Rust checks`).
- `cargo run` - built and reported listening on `0.0.0.0:3217`.
- `agent-browser --session bidforge-00979f0d5a87 open http://127.0.0.1:3217` - could not complete; browser navigation timed out when reaching the local host. No UI walkthrough is claimed.

## Submission status

- [x] Runnable local release with setup instructions
- [x] Source code, AGENTS.md, tests, and commit history available in the public repository
- [x] [Public GitHub repository created and pushed](https://github.com/SMKehTDOG2335/bidforge)
- [x] Remote CI run confirmed

The GitHub repository is public and GitHub Issues are enabled. The first pushed `main` commit passed the configured GitHub Actions checks.

# One-Month Challenge Evidence Pack

Project: **BidForge - sealed-bid procurement demo**  
Challenge start: **28 November 2026**  
Repository owner: **SMKehTDOG2335**

## Lifecycle stages

| Stage | Evidence | State |
|---|---|---|
| Understand | The supplied BidForge kit was treated as product reference. The open workspace repository had no commits or remotes; the new project was started in a separate repository. | Complete |
| Plan | [PLAN.md](PLAN.md) records the problem, first product slice, implementation choices, and later work. | Complete |
| Build | Native Rust scoring, SQLite demo storage, Axum HTTP routes, and a static browser UI are implemented. The default server bind is loopback. The closed demo RFQ includes a planted similar-bid case that triggers buyer confirmation before award. | Complete |
| Test | Formatting, all 13 unit tests, and Clippy passed locally. The optimized Windows executable starts on loopback; the packaged archive contents and SHA-256 were verified. Browser UI navigation could not reach the local host from the browser environment. | Complete with UI limitation |
| Review | Final diff review covered the loopback default, release instructions, issue forms, packaging script, and security/contribution policies. Prior review also fixed non-atomic close/award writes and silent scoring-weight fallback. | Complete |
| Document | README, changelog, release notes, run instructions, security/contribution policies, this evidence pack, AGENTS.md, plan, and architecture notes describe actual behavior and limitations. | Complete |
| Ship | Public repository [SMKehTDOG2335/bidforge](https://github.com/SMKehTDOG2335/bidforge) has the source and history. The [v0.1.0 Windows x64 release](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.1.0) includes a runnable executable archive and setup instructions. No hosted app URL is configured. | Complete |
| Automate | `.github/workflows/ci.yml` runs formatting, Clippy, and tests on pushes and pull requests. [GitHub Actions run 46142891177](https://github.com/SMKehTDOG2335/bidforge/actions/runs/46142891177) passed on commit `bec73fd` with `actions/checkout@v7`. | Complete |

## Capabilities and models used

- **Coding assistant:** Codex, GPT-6.
- **Application model:** None. The app makes no LLM or external API calls; scoring and quote checks are deterministic Rust code.
- **Tools:** local shell and Git, Rust/Cargo, the six requested skill instructions, GitHub repository access, and agent-browser for attempted local UI inspection.
- **Reference:** The supplied BidForge prep kit defines the procurement problem and scoring behavior. This build implements sealed bids, explainable scoring, outlier/tax/delivery checks, similar-bid warnings, and award confirmation. Quote-text AI import is deferred until a model provider and safe review/data flow are chosen.
- [Rust Anything](https://github.com/erkamyaman/rust-anything) demonstrates behavior-parity tests for Rust migrations. BidForge uses regression tests for scoring, anomaly thresholds, and bid redaction; it did not install or run that tool because there was no pre-existing implementation to port.
- **Privacy:** seed vendors, requests, and quotes are fictional; no credentials are stored in the repository.

## Verified results

- `cargo fmt --all -- --check` - passed.
- `cargo test --all-targets` - passed: 13 passed, 0 failed; binary target had 0 tests.
- `cargo clippy --all-targets -- -D warnings` - passed.
- `cargo build --release` - passed.
- `scripts/package-windows-release.cmd` - passed; archive includes `bidforge.exe`, `LICENSE`, `THIRD-PARTY-NOTICES.md`, and `RUNNING.txt`.
- Release executable startup - reported listening on `127.0.0.1:3219`.
- GitHub [v0.1.0 release](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.1.0) - published with the Windows x64 archive; GitHub reports the expected SHA-256 digest.
- `dist/bidforge-windows-x86_64.zip` - built locally; SHA-256: `9cdce04d693f39561875e0920df809e022116e558388bf64326c01f9bb98bce5`.
- `agent-browser --session bidforge-00979f0d5a87 open http://127.0.0.1:3217` - could not complete; browser navigation timed out when reaching the local host. No UI walkthrough is claimed.

## Submission status

- [x] Runnable local release with setup instructions
- [x] Source code, AGENTS.md, tests, and commit history available in the public repository
- [x] [Public GitHub repository created and pushed](https://github.com/SMKehTDOG2335/bidforge)
- [x] [Codex evidence pack](https://github.com/SMKehTDOG2335/bidforge/blob/main/docs/EVIDENCE.md)
- [x] [Runnable Windows x64 release](https://github.com/SMKehTDOG2335/bidforge/releases/latest/download/bidforge-windows-x86_64.zip) published
- [x] [Remote CI run 46142891177](https://github.com/SMKehTDOG2335/bidforge/actions/runs/46142891177) passed

The GitHub repository is public and GitHub Issues are enabled. See the linked release and Actions run history for current artifacts and check results.

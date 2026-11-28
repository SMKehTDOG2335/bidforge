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
- **Tools:** local shell and Git, Rust/Cargo, GitHub repository access, and the local review-agent skill. The six requested `npx skills use` commands were attempted on 2026-11-28, but npm registry DNS resolution failed (`ENOTFOUND registry.npmjs.org`), so their generated remote instructions could not be read. The local browser environment could not reach the app's loopback server; no visual walkthrough is claimed.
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

## Marketplace MVP iteration (branch `codex/multiplayer-mvp`)

The original evidence above documents the published v0.1.0 fictional-data demo. The marketplace iteration replaces its role selector with buyer/vendor accounts and is released as v0.2.0 from `codex/multiplayer-mvp`. It is not merged to `main` or deployed to the live Render service.

- Buyers and vendors register separate accounts; password hashes use PBKDF2-HMAC-SHA256 and login sessions use random server-side tokens stored by hash.
- Buyers can choose the scoring weights before publishing; vendors see the same published criteria before they bid. A what-if ranking or held-bid override cannot expose an award action; restoring the award ranking returns to the published criteria.
- Buyers create line-item requests. Request ownership is enforced by the HTTP API.
- Vendors submit bids tied to their account. Vendors receive their own bid only; buyer responses omit price fields while a request is open. Event details are redacted from vendor responses.
- Awards require a 10–500 character buyer rationale. Vendors who submitted a bid can read that rationale in the request activity and revisit closed requests from their bid history; award and competitor price details remain private. The HTTP lifecycle test checks invalid-note rejection, participant feedback, nonparticipant redaction, and bid isolation.
- The HTTP integration test exercises separate buyer/vendor accounts, unauthorized access, owner isolation, sealed bid behavior, close, scoring, and award. It also checks that the vendor cannot read the award price from the activity event.
- On 28 November 2026, `cargo check --all-targets --offline`, `cargo fmt --all -- --check`, `cargo test --all-targets --offline` (19 passed, 0 failed), `cargo clippy --all-targets --offline -- -D warnings`, `node --check static/app.js`, and `git diff --check` passed locally.
- `cmd /c scripts\package-windows-release.cmd` created `dist/bidforge-windows-x86_64.zip` for v0.2.0. Local SHA-256: `978d90ac2f531b6085a976cd9af026cb4cd322f603eb838eadc05ad068a26453`. The ZIP contains `bidforge.exe`, `LICENSE`, `THIRD-PARTY-NOTICES.md`, and marketplace setup instructions in `RUNNING.txt`.
- The packaged executable started and reported listening on `127.0.0.1:3102`. The in-app browser and a separate PowerShell request could not reach the isolated process, so browser UI behavior is not visually verified.
- Tag commit `d49feead77c00de1c91941be04a3db25faa104e5` passed [Rust checks](https://github.com/SMKehTDOG2335/bidforge/actions/runs/46175344859) and [Windows release workflow](https://github.com/SMKehTDOG2335/bidforge/actions/runs/46175344981). Both concluded successfully.
- The [v0.2.0 GitHub Release](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.2.0) contains the Windows archive and SHA-256 sidecar. GitHub reports the uploaded ZIP digest as `sha256:701b51bf4221fd055091172f0568f1c81c8fd1cf968d2a4f0f0c71308afd3c74`. The public Render service remains on the earlier demo; no hosted marketplace deployment is claimed.
- Known UAT limitations: free Render persistence is ephemeral; no email verification, account recovery, rate limiting, or verified business identity exists. Keep data fictional.

## Marketplace shipping status

- The buyer/vendor source and history are public on `codex/multiplayer-mvp`; the release version is 0.2.0.
- The public [v0.2.0 Windows x64 release](https://github.com/SMKehTDOG2335/bidforge/releases/tag/v0.2.0) is built from this marketplace branch. It is a runnable local server, not a public hosted service URL.
- `main` and the configured Render UAT service remain the earlier demo. A marketplace deployment still requires review/merge and a Render deploy; free Render data is ephemeral.
- The API integration test exercises buyer registration, vendor registration, request ownership, bid redaction, custom published criteria, closing, evaluation, and award. Browser QA remains unverified because this executor and its embedded browser could not reach the Rust server's loopback port.
- The Windows release workflow published the archive and checksum from the v0.2.0 tag. Local package contents and executable startup were verified separately.

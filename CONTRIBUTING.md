# Contributing

BidForge is a personal challenge project under an all-rights-reserved license. Please open an issue to discuss a change before sending a pull request. Code contributions require prior written permission and an explicit agreement about licensing.

For a bug report, include the steps to reproduce it and the expected and actual behavior. Use only the fictional seed data and remove personal, customer, employer, and credential information from logs.

For local code changes, run:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

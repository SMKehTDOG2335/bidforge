# BidForge evaluator demo

This branch hosts the credential-free, fictional evaluator scenario. GitHub Pages serves only `docs/`. The browser can close the scenario’s request, compare two quotes, adjust the price weight, and record one award. A timed walkthrough replays the same actions and includes captions. The site makes no application API calls and all demo changes reset on reload.

`docs/scenarios.js` is generated from BidForge’s Rust scoring function. To regenerate it, place `generate-evaluator.rs` at `examples/evaluator.rs` in a temporary checkout of the BidForge app and run `cargo run --locked --quiet --example evaluator`. Prefix its single JSON line with `const evaluatorScenarios = ` and append a semicolon. The demo uses the published main branch’s scoring engine at `d925149`.

Preview `docs/` with a local static HTTP server. The main repository’s runnable release includes the Rust HTTP server and SQLite.

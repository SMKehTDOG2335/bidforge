# BidForge plan

## Problem

Vendor quote comparisons are hard to inspect when prices, delivery promises, and evaluation criteria live in separate spreadsheets. The first build focuses on two needs: keep offers private until the deadline and make a buyer's decision explainable afterwards.

## Product slice

1. Seed one closed and one open fictional request.
2. Let a buyer inspect the closed request's bids and evaluation.
3. Let vendors submit or update quotes for the open request.
4. Keep those prices out of every buyer-facing response until the request closes.
5. Record deadline closures and awards in an audit history.

## Implementation choices

- Rust domain functions are pure and covered by unit tests.
- Axum handles HTTP; SQLite stores the demo records.
- The browser client is static HTML, CSS, and JavaScript.
- No account service, production identity, or hosted model is required for the runnable demo.
- The role switch exists only to make the demo navigable; it provides no real access control.

## Later work

- Replace the shared UAT access gate and demo role selector with individual identity, authorization, and organization boundaries before using real procurement data.
- Add RFQ creation and richer award export.
- Add quote-text extraction only after choosing and documenting a model provider and a safe review flow.
- Complete and verify the Render UAT deployment; the Blueprint currently uses an authenticated shared gate and persistent SQLite.
- Add browser end-to-end coverage for the full buyer/vendor lifecycle.

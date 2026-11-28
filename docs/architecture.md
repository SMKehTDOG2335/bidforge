# Architecture

```mermaid
flowchart TB
  Browser[Static HTML, CSS, JavaScript] -->|same-origin JSON and HttpOnly cookie| HTTP[Axum routes]
  HTTP --> Auth[src/auth.rs<br/>PBKDF2 passwords and opaque sessions]
  HTTP --> Rules[src/domain.rs<br/>scores, totals, review flags]
  HTTP --> Store[src/store.rs<br/>SQLite migrations, seed, queries]
  Store --> DB[(SQLite accounts, RFQs, bids, audit events)]
```

The HTTP layer resolves the session from the server-side SQLite store and determines the account role from that record. Buyers can manage only RFQs they created. Vendors can submit and read their own bids. Buyer-facing bid data omits price values until the RFQ is closed. Scoring is deterministic and separate from HTTP and storage.

The default local server binds to loopback. Render UAT adds a shared HTTP Basic gate and uses `/tmp` for SQLite; that free filesystem is ephemeral. Neither the shared gate nor the current account model is a production identity or durable multi-tenant system.

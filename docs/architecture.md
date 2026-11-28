# Architecture

```mermaid
flowchart TB
  UI[Static browser client] -->|JSON over same origin| HTTP[Axum routes]
  HTTP --> Rules[src/domain.rs<br/>scores, totals, checks]
  HTTP --> SQL[src/store.rs<br/>SQLite queries and demo seed]
  SQL --> DB[(data/bidforge.sqlite3)]
```

The HTTP layer owns role-aware response shaping and input validation. `domain.rs` contains deterministic scoring and anomaly rules. `store.rs` owns persistence. The role cookie is a demo switch only; it is not an authentication boundary.

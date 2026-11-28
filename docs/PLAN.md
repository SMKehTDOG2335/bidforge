# BidForge plan

## Problem

Small businesses that routinely source goods can struggle to coordinate suppliers and compare quotes on a like-for-like basis. See [Business problem and product hypothesis](BUSINESS_PROBLEM.md) for research evidence, limits, and a customer-validation plan.

## Marketplace MVP

1. Give each buyer and vendor a separate account with a server-side session.
2. Let a buyer publish an RFQ with line items, a budget, delivery requirements, and a closing time.
3. Let vendors browse open requests and create or update their own offer.
4. Keep bid price fields hidden from the buyer until close, and isolate bids by vendor.
5. Let only the owning buyer close the request, review deterministic weighted scoring and warning signals, and record an award.
6. Record important sourcing actions in an audit history.

## Verified implementation

- Rust domain functions contain scoring and review rules; Axum routes enforce account roles, request ownership, and response redaction.
- PBKDF2-HMAC-SHA256 password hashing and opaque random server-side sessions are implemented in `src/auth.rs`.
- SQLite persists accounts, supplier profiles, RFQs, items, bids, and events in the configured database.
- The browser client provides registration, sign-in, buyer RFQ creation, vendor bidding, comparison, close, and award interactions.
- Seed RFQs remain fictional read-only examples so new accounts can exercise the real workflow without owning or changing sample requests.

## Known gaps before production use

- No email verification, password reset, MFA, organization administration, or formal identity verification.
- The database has no multi-tenant organization model or durable managed database deployment. Free Render storage is temporary and may reset.
- No payments, contract signing, logistics, external supplier catalog, or end-customer portal.
- No RFQ invitations, saved catalogs, repeat-order templates, or private vendor-specific follow-up; the shared award rationale is only a first step. Validate these needs with buyers and vendors before choosing the next product slice.
- Rate limiting and a robust account abuse/recovery process are not implemented.
- Browser end-to-end testing and a hosted marketplace UAT deployment remain outstanding. The v0.2.0 Windows release is available for local use.

Keep all testing on fictional data. Do not put confidential bids or customer information in the UAT service.

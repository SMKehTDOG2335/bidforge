# Business problem and product hypothesis

## The problem to solve

Small Indian businesses repeatedly buy routine, specifiable goods—such as packaging, office supplies, pantry, housekeeping, and IT equipment—while coordinating multiple suppliers. Buyers can struggle to compare offers that differ in price, GST, delivery, and terms. Suppliers, especially small firms, need clear opportunities and a fair way to compete without the overhead of a large tender process.

This is a focused starting segment for BidForge: **repeat, line-item sourcing for small businesses and MSMEs**. The first product should help a buyer publish one clear request, receive comparable sealed offers, see why an offer ranks as it does, and retain a human-reviewed award record. Vendors should be able to respond with a structured offer and receive clearer post-decision feedback over time.

## Evidence and limits

- The Economic Times reported a 2026 LocalCircles survey of more than 16,000 MSMEs across 137 districts. The article says respondents commonly purchased categories including office supplies, packaging, pantry, and housekeeping; cited challenges include managing suppliers, comparing suppliers, GST/invoice compliance, price volatility, availability, and delayed delivery. It also reports that surveyed marketplace users more often completed purchases within a week than traditional-channel users. This is a reported survey, not a causal study of BidForge or proof that a new marketplace will acquire customers. [Economic Times report on the LocalCircles MSME survey](https://economictimes.indiatimes.com/small-biz/sme-sector/world-msme-day-2026-supplier-gaps-invoice-compliance-credit-access-continue-to-hit-5-in-10-msmes/articleshow/132013668.cms)
- The RBI's *Report of the Expert Committee on Micro, Small and Medium Enterprises* documents procurement barriers reported for SMEs, including unclear selection criteria, too much emphasis on price over value, lack of award rationale, and lack of supplier feedback. Its procurement section concerns public procurement and cites older source material; it is useful as a design signal, not a direct estimate of today's private-market demand. [RBI report, section 4.4](https://www.rbi.org.in/Scripts/PublicationReportDetails.aspx?ID=924&UrlPage=)
- The Government of India's *Economic Survey 2025–26* describes delayed payments and strained buyer-supplier relationships as a working-capital challenge for MSMEs. BidForge's current MVP does **not** manage invoices, payments, or disputes; this supports emphasizing explicit payment terms in the bid comparison, not claiming to solve collections. [Economic Survey 2025–26, chapter 8](https://www.indiabudget.gov.in/economicsurvey/doc/eschapter/echap08.pdf)

BidForge is not a replacement for GeM, a public-tender compliance system, an ERP, or a payment/dispute service. The initial wedge is a private buyer's structured quote round for everyday recurring purchases.

## How the current build addresses it

- Buyers state the request once, including line items, quantities, budget, delivery expectation, and close time.
- Vendors quote each requested line and state delivery and payment/warranty terms.
- The buyer receives comparable submissions, with price hidden until closing; GST, delivery, budget, and similar-price checks flag items for human review.
- A deterministic weighted comparison and audit trail support the buyer's decision. The buyer records a concise award rationale that participating vendors can read after the decision; award price details remain private to vendors.

The current build is only an MVP: it has open vendor registration and no verified identities, RFQ invitations, saved catalogs, repeat-order templates, purchase orders, invoice handling, or private supplier-specific feedback. Buyers can set scoring weights when creating an RFQ; the published weights are visible to vendors and remain fixed for the award. The shared award rationale is a first step toward transparent outcomes, not tailored supplier coaching. These gaps should guide customer validation, not be described as existing features.

## Validate before expanding

Interview at least five small-business buyers and five local suppliers who actually participate in recurring quote rounds. Ask them to walk through their most recent sourcing event, including how they collect quotes, reconcile GST and delivery differences, choose a supplier, and explain the result. Do not pitch the product until their existing workflow is understood.

In a fictional-data UAT, measure:

- How long it takes a buyer to publish a complete request and compare offers.
- Whether buyers receive at least three complete, comparable offers and choose to use the score as a check rather than an automatic award.
- How long a vendor takes to understand the brief and submit a complete offer; whether bid privacy affects willingness to participate.
- Whether buyers and vendors want invitation controls, repeat templates, award rationale, and post-award feedback before those are prioritized.

Only use real business data after identity, tenant isolation, security, retention, and durable storage are designed and reviewed. Free Render UAT is disposable and must use fictional data.

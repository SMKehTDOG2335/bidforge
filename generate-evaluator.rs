use bidforge::domain::{Bid, BidLine, BidStatus, Item, Rfq, Vendor, Weights, score_bids};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let items = [Item {
        id: "headset".into(),
        product: "USB headsets".into(),
        quantity: 100,
        unit: "each".into(),
        expected_gst: 18,
    }];
    let request = Rfq {
        id: "demo-rfq".into(),
        code: "RFQ-DEMO-01".into(),
        title: "USB headsets for a support team".into(),
        category: "Office equipment".into(),
        budget_paise: 12_000_000,
        status: "closed".into(),
        closes_at: 0,
        delivery_days: 10,
        weights: Weights::default(),
        awarded_bid_id: None,
    };
    let bids = [
        Bid {
            id: "harbor".into(),
            rfq_id: request.id.clone(),
            vendor: Vendor {
                id: "harbor".into(),
                name: "Harbor Office Supply".into(),
                city: "Pune".into(),
                rating: 4.8,
                on_time_rate: 0.98,
            },
            delivery_days: 5,
            payment_days: 45,
            warranty_months: 24,
            submitted_at: 1,
            lines: vec![BidLine {
                item_id: items[0].id.clone(),
                unit_price_paise: 100_000,
                gst_percent: 18,
            }],
        },
        Bid {
            id: "summit".into(),
            rfq_id: request.id.clone(),
            vendor: Vendor {
                id: "summit".into(),
                name: "Summit Business Goods".into(),
                city: "Mumbai".into(),
                rating: 4.4,
                on_time_rate: 0.92,
            },
            delivery_days: 9,
            payment_days: 30,
            warranty_months: 12,
            submitted_at: 2,
            lines: vec![BidLine {
                item_id: items[0].id.clone(),
                unit_price_paise: 85_000,
                gst_percent: 18,
            }],
        },
    ];

    let mut scenarios = Vec::new();
    for price in 20..=90 {
        let delivery = 70_u8.saturating_sub(price).min(40);
        let quality = (90 - price - delivery).min(15);
        let reliability = (95 - price - delivery - quality).min(10);
        let terms = 100 - price - delivery - quality - reliability;
        let weights = Weights { price, delivery, quality, reliability, terms };
        let ranked = score_bids(&request, &items, &bids, &weights, &[])?;
        let rows: Vec<_> = ranked
            .into_iter()
            .map(|row| {
                assert_eq!(row.status, BidStatus::Ranked);
                json!({
                    "id": row.bid.id,
                    "vendor": row.bid.vendor.name,
                    "totalPaise": row.total_paise.expect("ranked quote has a total"),
                    "deliveryDays": row.bid.delivery_days,
                    "paymentDays": row.bid.payment_days,
                    "warrantyMonths": row.bid.warranty_months,
                    "score": row.score.expect("ranked quote has a score"),
                })
            })
            .collect();
        scenarios.push(json!({ "weights": weights, "quotes": rows }));
    }
    assert_eq!(scenarios[30]["quotes"][0]["id"], "harbor");
    assert_eq!(scenarios[60]["quotes"][0]["id"], "summit");
    println!("{}", serde_json::to_string(&scenarios)?);
    Ok(())
}

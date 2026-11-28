//! Deterministic procurement rules. No HTTP, database, or model calls belong here.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Weights {
    pub price: u8,
    pub delivery: u8,
    pub quality: u8,
    pub reliability: u8,
    pub terms: u8,
}

impl Default for Weights {
    fn default() -> Self {
        Self {
            price: 50,
            delivery: 20,
            quality: 15,
            reliability: 10,
            terms: 5,
        }
    }
}

impl Weights {
    pub fn validate(&self) -> Result<(), &'static str> {
        let total = u16::from(self.price)
            + u16::from(self.delivery)
            + u16::from(self.quality)
            + u16::from(self.reliability)
            + u16::from(self.terms);
        if total != 100 {
            return Err("Scoring weights must add up to 100");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rfq {
    pub id: String,
    pub code: String,
    pub title: String,
    pub category: String,
    pub budget_paise: i64,
    pub status: String,
    pub closes_at: i64,
    pub delivery_days: u32,
    pub weights: Weights,
    pub awarded_bid_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub product: String,
    pub quantity: u32,
    pub unit: String,
    pub expected_gst: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vendor {
    pub id: String,
    pub name: String,
    pub city: String,
    pub rating: f64,
    pub on_time_rate: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BidLine {
    pub item_id: String,
    pub unit_price_paise: i64,
    pub gst_percent: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bid {
    pub id: String,
    pub rfq_id: String,
    pub vendor: Vendor,
    pub delivery_days: u32,
    pub payment_days: u32,
    pub warranty_months: u32,
    pub submitted_at: i64,
    pub lines: Vec<BidLine>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum BidStatus {
    Ranked,
    Held,
    Disqualified,
}

impl BidStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Ranked => "RANKED",
            Self::Held => "HELD",
            Self::Disqualified => "DISQUALIFIED",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Subscores {
    pub price: f64,
    pub delivery: f64,
    pub quality: f64,
    pub reliability: f64,
    pub terms: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RankedBid {
    pub bid: Bid,
    pub total_paise: Option<i64>,
    pub status: BidStatus,
    pub reason: Option<String>,
    pub scores: Option<Subscores>,
    pub score: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Anomaly {
    pub code: String,
    pub severity: String,
    pub vendor: String,
    pub bid_id: String,
    pub message: String,
}

pub fn compute_total(bid: &Bid, items: &[Item]) -> Result<i64, String> {
    let item_by_id: std::collections::HashMap<&str, &Item> =
        items.iter().map(|item| (item.id.as_str(), item)).collect();
    let mut seen = HashSet::new();
    let mut total = 0_i64;
    for line in &bid.lines {
        let item = item_by_id
            .get(line.item_id.as_str())
            .ok_or_else(|| "Bid contains an unknown item".to_string())?;
        if !seen.insert(line.item_id.as_str()) {
            return Err("Bid contains a duplicate line item".into());
        }
        if line.unit_price_paise <= 0 || line.gst_percent > 28 {
            return Err("Price must be positive and GST must be at most 28%".into());
        }
        let taxable = i64::from(item.quantity)
            .checked_mul(line.unit_price_paise)
            .ok_or_else(|| "Bid total overflow".to_string())?;
        let tax = taxable
            .checked_mul(i64::from(line.gst_percent))
            .and_then(|v| v.checked_add(50))
            .ok_or_else(|| "Tax total overflow".to_string())?
            / 100;
        total = total
            .checked_add(taxable)
            .and_then(|v| v.checked_add(tax))
            .ok_or_else(|| "Bid total overflow".to_string())?;
    }
    Ok(total)
}

fn is_complete(bid: &Bid, items: &[Item]) -> bool {
    bid.lines.len() == items.len()
        && bid
            .lines
            .iter()
            .map(|line| line.item_id.as_str())
            .collect::<BTreeSet<_>>()
            == items
                .iter()
                .map(|item| item.id.as_str())
                .collect::<BTreeSet<_>>()
}

fn median(mut values: Vec<i64>) -> i64 {
    values.sort_unstable();
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        let lower = values[middle - 1];
        let upper = values[middle];
        lower / 2 + upper / 2 + (lower % 2 + upper % 2) / 2
    } else {
        values[middle]
    }
}

fn clamp_score(value: f64) -> f64 {
    value.clamp(0.0, 100.0)
}

pub fn score_bids(
    rfq: &Rfq,
    items: &[Item],
    bids: &[Bid],
    weights: &Weights,
    include_held: &[String],
) -> Result<Vec<RankedBid>, String> {
    weights.validate().map_err(str::to_string)?;
    let mut rows = Vec::with_capacity(bids.len());
    for bid in bids {
        if !is_complete(bid, items) {
            rows.push(RankedBid {
                bid: bid.clone(),
                total_paise: None,
                status: BidStatus::Disqualified,
                reason: Some("Incomplete line items".into()),
                scores: None,
                score: None,
            });
            continue;
        }
        let total = compute_total(bid, items)?;
        let over_limit = i128::from(total) * 100 > i128::from(rfq.budget_paise) * 125;
        rows.push(RankedBid {
            bid: bid.clone(),
            total_paise: Some(total),
            status: if over_limit {
                BidStatus::Disqualified
            } else {
                BidStatus::Ranked
            },
            reason: over_limit.then(|| "More than 25% over budget".into()),
            scores: None,
            score: None,
        });
    }
    let complete_totals: Vec<i64> = rows.iter().filter_map(|row| row.total_paise).collect();
    if complete_totals.is_empty() {
        return Ok(rows);
    }
    let midpoint = median(complete_totals);
    for row in &mut rows {
        if row.status == BidStatus::Ranked
            && i128::from(row.total_paise.unwrap_or_default()) * 100 < i128::from(midpoint) * 65
        {
            row.status = BidStatus::Held;
            row.reason = Some("Unusually low total; request vendor justification".into());
        }
    }
    let eligible: Vec<&RankedBid> = rows
        .iter()
        .filter(|row| row.status == BidStatus::Ranked)
        .collect();
    let baseline: Vec<&RankedBid> = if eligible.is_empty() {
        rows.iter()
            .filter(|row| row.total_paise.is_some() && row.status != BidStatus::Disqualified)
            .collect()
    } else {
        eligible
    };
    let lowest_total = baseline
        .iter()
        .filter_map(|row| row.total_paise)
        .min()
        .unwrap_or(1)
        .max(1);
    let fastest_days = baseline
        .iter()
        .filter(|row| row.bid.delivery_days <= rfq.delivery_days)
        .map(|row| row.bid.delivery_days)
        .min()
        .unwrap_or(1)
        .max(1);

    for row in rows
        .iter_mut()
        .filter(|row| row.status != BidStatus::Disqualified)
    {
        let total = row.total_paise.unwrap_or(1).max(1);
        let delivery_score = if row.bid.delivery_days <= rfq.delivery_days {
            100.0 * f64::from(fastest_days) / f64::from(row.bid.delivery_days.max(1))
        } else {
            0.0
        };
        let scores = Subscores {
            price: 100.0 * (lowest_total as f64) / (total as f64),
            delivery: clamp_score(delivery_score),
            quality: clamp_score(if row.bid.vendor.rating > 0.0 {
                row.bid.vendor.rating * 20.0
            } else {
                50.0
            }),
            reliability: clamp_score(if row.bid.vendor.on_time_rate > 0.0 {
                row.bid.vendor.on_time_rate * 100.0
            } else {
                50.0
            }),
            terms: clamp_score(
                (f64::from(row.bid.payment_days) / 45.0 * 70.0)
                    + (f64::from(row.bid.warranty_months) / 24.0 * 30.0),
            ),
        };
        let final_score = (scores.price * f64::from(weights.price)
            + scores.delivery * f64::from(weights.delivery)
            + scores.quality * f64::from(weights.quality)
            + scores.reliability * f64::from(weights.reliability)
            + scores.terms * f64::from(weights.terms))
            / 100.0;
        row.score = Some((final_score * 10.0).round() / 10.0);
        row.scores = Some(scores);
    }
    let included: HashSet<&str> = include_held.iter().map(String::as_str).collect();
    rows.sort_by(|a, b| {
        let rank_a = a.status == BidStatus::Ranked
            || (a.status == BidStatus::Held && included.contains(a.bid.id.as_str()));
        let rank_b = b.status == BidStatus::Ranked
            || (b.status == BidStatus::Held && included.contains(b.bid.id.as_str()));
        rank_b
            .cmp(&rank_a)
            .then_with(|| b.score.unwrap_or(-1.0).total_cmp(&a.score.unwrap_or(-1.0)))
            .then_with(|| {
                a.total_paise
                    .unwrap_or(i64::MAX)
                    .cmp(&b.total_paise.unwrap_or(i64::MAX))
            })
            .then_with(|| a.bid.submitted_at.cmp(&b.bid.submitted_at))
    });
    Ok(rows)
}

pub fn detect_anomalies(rfq: &Rfq, items: &[Item], bids: &[Bid]) -> Vec<Anomaly> {
    let totals: Vec<(Bid, i64)> = bids
        .iter()
        .filter(|bid| is_complete(bid, items))
        .filter_map(|bid| {
            compute_total(bid, items)
                .ok()
                .map(|total| (bid.clone(), total))
        })
        .collect();
    if totals.is_empty() {
        return Vec::new();
    }
    let midpoint = median(totals.iter().map(|(_, total)| *total).collect());
    let mut anomalies = Vec::new();
    for (bid, total) in &totals {
        let mut add = |code: &str, severity: &str, message: &str| {
            anomalies.push(Anomaly {
                code: code.into(),
                severity: severity.into(),
                vendor: bid.vendor.name.clone(),
                bid_id: bid.id.clone(),
                message: message.into(),
            })
        };
        if i128::from(*total) * 100 < i128::from(midpoint) * 70 {
            add(
                "LOW_OUTLIER",
                if i128::from(*total) * 100 < i128::from(midpoint) * 65 {
                    "CRITICAL"
                } else {
                    "WARN"
                },
                "Quote is far below the median; confirm scope and pricing.",
            );
        }
        if i128::from(*total) * 100 > i128::from(midpoint) * 140 {
            add("HIGH_OUTLIER", "INFO", "Quote is far above the median.");
        }
        if *total > rfq.budget_paise {
            add("OVER_BUDGET", "WARN", "Quote exceeds the request budget.");
        }
        if bid.delivery_days > rfq.delivery_days {
            add(
                "LATE_DELIVERY",
                "WARN",
                "Delivery estimate misses the requested date.",
            );
        }
        let item_rates: std::collections::HashMap<&str, u8> = items
            .iter()
            .map(|item| (item.id.as_str(), item.expected_gst))
            .collect();
        if bid.lines.iter().any(|line| {
            item_rates
                .get(line.item_id.as_str())
                .is_some_and(|rate| *rate != line.gst_percent)
        }) {
            add(
                "GST_MISMATCH",
                "CRITICAL",
                "A line uses a GST rate that differs from the request.",
            );
        }
    }
    for left_index in 0..totals.len() {
        for right_index in (left_index + 1)..totals.len() {
            let (left, left_total) = &totals[left_index];
            let (right, right_total) = &totals[right_index];
            let lower_total = (*left_total).min(*right_total);
            if (i128::from(*left_total) - i128::from(*right_total)).abs() * 10_000
                > i128::from(lower_total) * 50
            {
                continue;
            }
            let right_prices: std::collections::HashMap<&str, i64> = right
                .lines
                .iter()
                .map(|line| (line.item_id.as_str(), line.unit_price_paise))
                .collect();
            let matching_lines = left
                .lines
                .iter()
                .filter(|line| {
                    right_prices.get(line.item_id.as_str()) == Some(&line.unit_price_paise)
                })
                .count();
            if matching_lines * 100 < left.lines.len() * 80 {
                continue;
            }
            let message = "Similar totals and matching unit prices on most lines merit review; this is not proof of collusion.";
            for bid in [left, right] {
                anomalies.push(Anomaly {
                    code: "COLLUSION_SUSPECT".into(),
                    severity: "CRITICAL".into(),
                    vendor: bid.vendor.name.clone(),
                    bid_id: bid.id.clone(),
                    message: message.into(),
                });
            }
        }
    }
    anomalies
}

pub fn explain_winner(rows: &[RankedBid], anomalies: &[Anomaly]) -> String {
    let ranked: Vec<&RankedBid> = rows
        .iter()
        .filter(|row| row.status == BidStatus::Ranked && row.score.is_some())
        .collect();
    let Some(winner) = ranked.first() else {
        return "No complete, eligible bids are available to rank.".into();
    };
    let Some(runner) = ranked.get(1) else {
        return format!(
            "{} leads with {:.1} points. It is the only eligible bid.",
            winner.bid.vendor.name,
            winner.score.unwrap_or_default()
        );
    };
    let runner_total = runner.total_paise.unwrap_or_default().max(1);
    let delta = (runner_total - winner.total_paise.unwrap_or_default()) as f64
        / runner_total as f64
        * 100.0;
    let relevant = anomalies
        .iter()
        .filter(|flag| {
            flag.vendor == winner.bid.vendor.name || flag.vendor == runner.bid.vendor.name
        })
        .count();
    format!(
        "{} leads with {:.1} points, costs {:.1}% less than {}, and delivers in {} days. {} relevant quote checks flagged.",
        winner.bid.vendor.name,
        winner.score.unwrap_or_default(),
        delta,
        runner.bid.vendor.name,
        winner.bid.delivery_days,
        relevant
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Rfq, Vec<Item>, Vec<Bid>) {
        let rfq = Rfq {
            id: "r1".into(),
            code: "R-1".into(),
            title: "Demo request".into(),
            category: "IT".into(),
            budget_paise: 1_000_000,
            status: "CLOSED".into(),
            closes_at: 0,
            delivery_days: 12,
            weights: Weights::default(),
            awarded_bid_id: None,
        };
        let items = vec![Item {
            id: "i1".into(),
            product: "Laptop".into(),
            quantity: 1,
            unit: "each".into(),
            expected_gst: 18,
        }];
        let bid =
            |id: &str, vendor: &str, price: i64, delivery: u32, submitted: i64, gst: u8| Bid {
                id: id.into(),
                rfq_id: "r1".into(),
                vendor: Vendor {
                    id: vendor.into(),
                    name: vendor.into(),
                    city: "Pune".into(),
                    rating: 4.0,
                    on_time_rate: 0.9,
                },
                delivery_days: delivery,
                payment_days: 30,
                warranty_months: 12,
                submitted_at: submitted,
                lines: vec![BidLine {
                    item_id: "i1".into(),
                    unit_price_paise: price,
                    gst_percent: gst,
                }],
            };
        (
            rfq,
            items,
            vec![
                bid("b1", "Alpha", 50_000, 8, 2, 18),
                bid("b2", "Beta", 60_000, 10, 1, 12),
            ],
        )
    }

    #[test]
    fn rejects_weights_that_do_not_total_one_hundred() {
        let weights = Weights {
            price: 49,
            ..Weights::default()
        };
        assert!(weights.validate().is_err());
    }

    #[test]
    fn median_of_large_totals_does_not_overflow() {
        assert_eq!(median(vec![i64::MAX, i64::MAX]), i64::MAX);
    }

    #[test]
    fn lowest_eligible_quote_gets_full_price_score() {
        let (rfq, items, bids) = fixture();
        let rows = score_bids(&rfq, &items, &bids, &rfq.weights, &[]).unwrap();
        let alpha = rows
            .iter()
            .find(|row| row.bid.vendor.name == "Alpha")
            .unwrap();
        assert_eq!(alpha.scores.as_ref().unwrap().price, 100.0);
    }

    #[test]
    fn new_unrated_vendors_receive_a_neutral_quality_and_reliability_score() {
        let (rfq, items, mut bids) = fixture();
        bids[0].vendor.rating = 0.0;
        bids[0].vendor.on_time_rate = 0.0;
        let rows = score_bids(&rfq, &items, &bids, &rfq.weights, &[]).unwrap();
        let new_vendor = rows.iter().find(|row| row.bid.id == "b1").unwrap();
        let scores = new_vendor.scores.as_ref().unwrap();
        assert_eq!(scores.quality, 50.0);
        assert_eq!(scores.reliability, 50.0);
    }

    #[test]
    fn late_delivery_receives_zero_delivery_score_and_is_flagged() {
        let (mut rfq, items, mut bids) = fixture();
        rfq.delivery_days = 9;
        bids[1].delivery_days = 10;
        let rows = score_bids(&rfq, &items, &bids, &rfq.weights, &[]).unwrap();
        let beta = rows
            .iter()
            .find(|row| row.bid.vendor.name == "Beta")
            .unwrap();
        assert_eq!(beta.scores.as_ref().unwrap().delivery, 0.0);
        assert!(
            detect_anomalies(&rfq, &items, &bids)
                .iter()
                .any(|flag| flag.code == "LATE_DELIVERY")
        );
    }

    #[test]
    fn gst_mismatch_is_critical() {
        let (rfq, items, bids) = fixture();
        let flags = detect_anomalies(&rfq, &items, &bids);
        assert!(flags.iter().any(|flag| flag.code == "GST_MISMATCH"
            && flag.severity == "CRITICAL"
            && flag.vendor == "Beta"));
    }

    #[test]
    fn similar_totals_with_identical_prices_on_eighty_percent_of_lines_are_flagged() {
        let (rfq, mut items, mut bids) = fixture();
        for index in 2..=5 {
            let item_id = format!("i{index}");
            items.push(Item {
                id: item_id.clone(),
                product: format!("Product {index}"),
                quantity: 1,
                unit: "each".into(),
                expected_gst: 18,
            });
            for bid in &mut bids {
                bid.lines.push(BidLine {
                    item_id: item_id.clone(),
                    unit_price_paise: 100,
                    gst_percent: 18,
                });
            }
        }
        bids[1].lines[0].unit_price_paise = bids[0].lines[0].unit_price_paise;
        bids[1].lines[0].gst_percent = bids[0].lines[0].gst_percent;
        bids[1].lines[4].unit_price_paise = 101;

        let flags = detect_anomalies(&rfq, &items, &bids);
        let collusion_flags: Vec<_> = flags
            .iter()
            .filter(|flag| flag.code == "COLLUSION_SUSPECT")
            .collect();
        assert_eq!(collusion_flags.len(), 2);
        assert!(
            collusion_flags
                .iter()
                .all(|flag| flag.severity == "CRITICAL")
        );
    }

    #[test]
    fn similar_totals_with_fewer_than_eighty_percent_matching_lines_are_not_flagged() {
        let (rfq, mut items, mut bids) = fixture();
        for index in 2..=5 {
            let item_id = format!("i{index}");
            items.push(Item {
                id: item_id.clone(),
                product: format!("Product {index}"),
                quantity: 1,
                unit: "each".into(),
                expected_gst: 18,
            });
            for bid in &mut bids {
                bid.lines.push(BidLine {
                    item_id: item_id.clone(),
                    unit_price_paise: 100,
                    gst_percent: 18,
                });
            }
        }
        bids[1].lines[0].unit_price_paise = bids[0].lines[0].unit_price_paise;
        bids[1].lines[0].gst_percent = bids[0].lines[0].gst_percent;
        bids[1].lines[3].unit_price_paise = 101;
        bids[1].lines[4].unit_price_paise = 101;

        let flags = detect_anomalies(&rfq, &items, &bids);
        assert!(flags.iter().all(|flag| flag.code != "COLLUSION_SUSPECT"));
    }

    #[test]
    fn tie_breaks_on_earlier_submission() {
        let (rfq, items, mut bids) = fixture();
        bids[1].lines[0].unit_price_paise = 50_000;
        bids[1].lines[0].gst_percent = 18;
        bids[1].delivery_days = bids[0].delivery_days;
        bids[1].submitted_at = 1;
        let rows = score_bids(&rfq, &items, &bids, &rfq.weights, &[]).unwrap();
        assert_eq!(rows[0].bid.vendor.name, "Beta");
    }

    #[test]
    fn incomplete_bid_is_disqualified() {
        let (rfq, mut items, mut bids) = fixture();
        items.push(Item {
            id: "i2".into(),
            product: "Bag".into(),
            quantity: 1,
            unit: "each".into(),
            expected_gst: 18,
        });
        let rows = score_bids(&rfq, &items, &bids, &rfq.weights, &[]).unwrap();
        assert!(rows.iter().all(|row| row.status == BidStatus::Disqualified));
        bids[0].lines.push(BidLine {
            item_id: "missing".into(),
            unit_price_paise: 100,
            gst_percent: 18,
        });
        assert!(compute_total(&bids[0], &items).is_err());
    }

    #[test]
    fn extreme_low_bid_is_held_until_included() {
        let (rfq, items, mut bids) = fixture();
        bids[0].lines[0].unit_price_paise = 20_000;
        let rows = score_bids(&rfq, &items, &bids, &rfq.weights, &[]).unwrap();
        assert!(
            rows.iter()
                .any(|row| row.bid.id == "b1" && row.status == BidStatus::Held)
        );
        let with_held = score_bids(&rfq, &items, &bids, &rfq.weights, &["b1".into()]).unwrap();
        assert_eq!(with_held[0].bid.id, "b1");
    }
}

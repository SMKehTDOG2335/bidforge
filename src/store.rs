//! SQLite setup, fictional starter data, and small query helpers.

use crate::domain::{Bid, BidLine, Item, Rfq, Vendor, Weights};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

pub fn open_database(path: &Path) -> rusqlite::Result<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
    }
    let connection = Connection::open(path)?;
    initialize(&connection)?;
    Ok(connection)
}

pub fn initialize(connection: &Connection) -> rusqlite::Result<()> {
    connection.execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS accounts (
           id TEXT PRIMARY KEY, email TEXT NOT NULL UNIQUE,
           display_name TEXT NOT NULL, company_name TEXT NOT NULL,
           role TEXT NOT NULL CHECK(role IN ('buyer','vendor')),
           password_salt BLOB NOT NULL, password_hash BLOB NOT NULL,
           created_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS sessions (
           token_hash BLOB PRIMARY KEY, account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
           expires_at INTEGER NOT NULL, created_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS vendors (
           id TEXT PRIMARY KEY, name TEXT NOT NULL, city TEXT NOT NULL,
           rating REAL NOT NULL, on_time_rate REAL NOT NULL
         );
         CREATE TABLE IF NOT EXISTS rfqs (
           id TEXT PRIMARY KEY, code TEXT UNIQUE NOT NULL, title TEXT NOT NULL,
           category TEXT NOT NULL, budget_paise INTEGER NOT NULL,
           status TEXT NOT NULL, closes_at INTEGER NOT NULL, delivery_days INTEGER NOT NULL,
           weights_json TEXT NOT NULL, awarded_bid_id TEXT
         );
         CREATE TABLE IF NOT EXISTS items (
           id TEXT PRIMARY KEY, rfq_id TEXT NOT NULL REFERENCES rfqs(id) ON DELETE CASCADE,
           product TEXT NOT NULL, quantity INTEGER NOT NULL, unit TEXT NOT NULL, expected_gst INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS bids (
           id TEXT PRIMARY KEY, rfq_id TEXT NOT NULL REFERENCES rfqs(id) ON DELETE CASCADE,
           vendor_id TEXT NOT NULL REFERENCES vendors(id), delivery_days INTEGER NOT NULL,
           payment_days INTEGER NOT NULL, warranty_months INTEGER NOT NULL,
           submitted_at INTEGER NOT NULL, UNIQUE(rfq_id, vendor_id)
         );
         CREATE TABLE IF NOT EXISTS bid_lines (
           bid_id TEXT NOT NULL REFERENCES bids(id) ON DELETE CASCADE,
           item_id TEXT NOT NULL REFERENCES items(id), unit_price_paise INTEGER NOT NULL,
           gst_percent INTEGER NOT NULL, PRIMARY KEY(bid_id, item_id)
         );
         CREATE TABLE IF NOT EXISTS audit_events (
           id INTEGER PRIMARY KEY AUTOINCREMENT, rfq_id TEXT NOT NULL REFERENCES rfqs(id) ON DELETE CASCADE,
           actor TEXT NOT NULL, action TEXT NOT NULL, detail_json TEXT NOT NULL, created_at INTEGER NOT NULL
         );",
    )?;
    ensure_column(
        connection,
        "vendors",
        "account_id",
        "TEXT REFERENCES accounts(id)",
    )?;
    ensure_column(
        connection,
        "rfqs",
        "buyer_account_id",
        "TEXT REFERENCES accounts(id)",
    )?;
    connection.execute_batch(
        "CREATE UNIQUE INDEX IF NOT EXISTS vendors_account_id ON vendors(account_id) WHERE account_id IS NOT NULL;",
    )?;
    let count: i64 = connection.query_row("SELECT COUNT(*) FROM rfqs", [], |row| row.get(0))?;
    if count == 0 {
        seed_demo(connection)?;
    }
    Ok(())
}

fn ensure_column(
    connection: &Connection,
    table: &str,
    column: &str,
    definition: &str,
) -> rusqlite::Result<()> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let names = statement.query_map([], |row| row.get::<_, String>(1))?;
    for name in names {
        if name? == column {
            return Ok(());
        }
    }
    connection.execute_batch(&format!(
        "ALTER TABLE {table} ADD COLUMN {column} {definition}"
    ))
}

fn seed_demo(connection: &Connection) -> rusqlite::Result<()> {
    let now = now_unix();
    let transaction = connection.unchecked_transaction()?;
    let vendors = [
        ("v1", "Juniper Office Systems", "Pune", 4.6, 0.95),
        ("v2", "Coastal Digital Supply", "Mumbai", 4.1, 0.88),
        ("v3", "Pinecone Procurement", "Jaipur", 4.3, 0.91),
        ("v4", "Maple Ridge Wholesale", "Kochi", 3.8, 0.82),
    ];
    for (id, name, city, rating, on_time) in vendors {
        transaction.execute(
            "INSERT INTO vendors(id,name,city,rating,on_time_rate) VALUES (?1,?2,?3,?4,?5)",
            params![id, name, city, rating, on_time],
        )?;
    }
    let weights = serde_json::to_string(&Weights::default())
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
    transaction.execute("INSERT INTO rfqs(id,code,title,category,budget_paise,status,closes_at,delivery_days,weights_json) VALUES ('r1','RFQ-2026-014','Laptop refresh for new starters','IT hardware',270000000,'CLOSED',?1,14,?2)", params![now - 3600, weights])?;
    transaction.execute("INSERT INTO rfqs(id,code,title,category,budget_paise,status,closes_at,delivery_days,weights_json) VALUES ('r2','RFQ-2026-015','Acoustic panels for studio','Workspace',25000000,'OPEN',?1,10,?2)", params![now + 2 * 86400, weights])?;
    transaction.execute("INSERT INTO rfqs(id,code,title,category,budget_paise,status,closes_at,delivery_days,weights_json) VALUES ('r3','RFQ-2026-016','Annual stationery supply','Office supplies',18000000,'DRAFT',?1,21,?2)", params![now + 7 * 86400, weights])?;

    let items = [
        ("i11", "r1", "14-inch business laptop", 24, "each", 18),
        ("i12", "r1", "Padded laptop sleeve", 24, "each", 18),
        ("i21", "r2", "Acoustic desk divider", 40, "each", 18),
        ("i22", "r2", "Under-desk cable tray", 40, "each", 18),
        (
            "i31",
            "r3",
            "A4 recycled paper, 500 sheets",
            300,
            "ream",
            12,
        ),
        ("i32", "r3", "Black ballpoint pen", 1000, "each", 18),
    ];
    for (id, rfq, product, quantity, unit, gst) in items {
        transaction.execute("INSERT INTO items(id,rfq_id,product,quantity,unit,expected_gst) VALUES (?1,?2,?3,?4,?5,?6)", params![id,rfq,product,quantity,unit,gst])?;
    }

    let closed_bids = [
        (
            "b11",
            "v1",
            8,
            30,
            24,
            69000_i64,
            2200_i64,
            18,
            18,
            now - 5400,
        ),
        ("b12", "v2", 12, 15, 12, 60000, 2000, 18, 18, now - 7200),
        ("b13", "v3", 10, 30, 18, 69000, 2200, 18, 18, now - 3600),
        ("b14", "v4", 7, 0, 12, 42000, 1500, 18, 18, now - 9000),
    ];
    for (
        id,
        vendor_id,
        delivery,
        payment,
        warranty,
        laptop_rupees,
        sleeve_rupees,
        laptop_gst,
        sleeve_gst,
        submitted,
    ) in closed_bids
    {
        transaction.execute("INSERT INTO bids(id,rfq_id,vendor_id,delivery_days,payment_days,warranty_months,submitted_at) VALUES (?1,'r1',?2,?3,?4,?5,?6)", params![id,vendor_id,delivery,payment,warranty,submitted])?;
        transaction.execute("INSERT INTO bid_lines(bid_id,item_id,unit_price_paise,gst_percent) VALUES (?1,'i11',?2,?3)", params![id,laptop_rupees * 100,laptop_gst])?;
        transaction.execute("INSERT INTO bid_lines(bid_id,item_id,unit_price_paise,gst_percent) VALUES (?1,'i12',?2,?3)", params![id,sleeve_rupees * 100,sleeve_gst])?;
    }
    for (id, vendor_id, price_a, price_b) in [
        ("b21", "v1", 3100_i64, 1250_i64),
        ("b22", "v3", 2950_i64, 1400_i64),
    ] {
        transaction.execute("INSERT INTO bids(id,rfq_id,vendor_id,delivery_days,payment_days,warranty_months,submitted_at) VALUES (?1,'r2',?2,8,30,12,?3)", params![id,vendor_id,now - 1800])?;
        transaction.execute("INSERT INTO bid_lines(bid_id,item_id,unit_price_paise,gst_percent) VALUES (?1,'i21',?2,18)", params![id,price_a * 100])?;
        transaction.execute("INSERT INTO bid_lines(bid_id,item_id,unit_price_paise,gst_percent) VALUES (?1,'i22',?2,18)", params![id,price_b * 100])?;
    }
    transaction.execute("INSERT INTO audit_events(rfq_id,actor,action,detail_json,created_at) VALUES ('r1','System','RFQ_CLOSED','{}',?1)", params![now - 3600])?;
    transaction.execute("INSERT INTO audit_events(rfq_id,actor,action,detail_json,created_at) VALUES ('r2','Vendor','BID_SUBMITTED','{}',?1)", params![now - 1800])?;
    transaction.commit()
}

pub fn list_rfqs(connection: &Connection) -> rusqlite::Result<Vec<Rfq>> {
    let mut statement = connection.prepare("SELECT id,code,title,category,budget_paise,status,closes_at,delivery_days,weights_json,awarded_bid_id FROM rfqs ORDER BY CASE status WHEN 'OPEN' THEN 0 WHEN 'CLOSED' THEN 1 WHEN 'AWARDED' THEN 2 ELSE 3 END, closes_at")?;
    statement.query_map([], read_rfq)?.collect()
}

pub fn get_rfq(connection: &Connection, id: &str) -> rusqlite::Result<Option<Rfq>> {
    connection.query_row("SELECT id,code,title,category,budget_paise,status,closes_at,delivery_days,weights_json,awarded_bid_id FROM rfqs WHERE id=?1", [id], read_rfq).optional()
}

fn read_rfq(row: &rusqlite::Row<'_>) -> rusqlite::Result<Rfq> {
    let weights_json: String = row.get(8)?;
    let weights = serde_json::from_str(&weights_json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(8, rusqlite::types::Type::Text, Box::new(error))
    })?;
    Ok(Rfq {
        id: row.get(0)?,
        code: row.get(1)?,
        title: row.get(2)?,
        category: row.get(3)?,
        budget_paise: row.get(4)?,
        status: row.get(5)?,
        closes_at: row.get(6)?,
        delivery_days: row.get(7)?,
        weights,
        awarded_bid_id: row.get(9)?,
    })
}

pub fn items_for(connection: &Connection, rfq_id: &str) -> rusqlite::Result<Vec<Item>> {
    let mut statement = connection.prepare(
        "SELECT id,product,quantity,unit,expected_gst FROM items WHERE rfq_id=?1 ORDER BY id",
    )?;
    statement
        .query_map([rfq_id], |row| {
            Ok(Item {
                id: row.get(0)?,
                product: row.get(1)?,
                quantity: row.get(2)?,
                unit: row.get(3)?,
                expected_gst: row.get(4)?,
            })
        })?
        .collect()
}

pub fn vendors(connection: &Connection) -> rusqlite::Result<Vec<Vendor>> {
    let mut statement =
        connection.prepare("SELECT id,name,city,rating,on_time_rate FROM vendors ORDER BY name")?;
    statement
        .query_map([], |row| {
            Ok(Vendor {
                id: row.get(0)?,
                name: row.get(1)?,
                city: row.get(2)?,
                rating: row.get(3)?,
                on_time_rate: row.get(4)?,
            })
        })?
        .collect()
}

pub fn bids_for(connection: &Connection, rfq_id: &str) -> rusqlite::Result<Vec<Bid>> {
    let headers = {
        let mut statement = connection.prepare("SELECT b.id,b.rfq_id,v.id,v.name,v.city,v.rating,v.on_time_rate,b.delivery_days,b.payment_days,b.warranty_months,b.submitted_at FROM bids b JOIN vendors v ON v.id=b.vendor_id WHERE b.rfq_id=?1 ORDER BY b.submitted_at,b.id")?;
        statement
            .query_map([rfq_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    Vendor {
                        id: row.get(2)?,
                        name: row.get(3)?,
                        city: row.get(4)?,
                        rating: row.get(5)?,
                        on_time_rate: row.get(6)?,
                    },
                    row.get::<_, u32>(7)?,
                    row.get::<_, u32>(8)?,
                    row.get::<_, u32>(9)?,
                    row.get::<_, i64>(10)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    let mut bids = Vec::with_capacity(headers.len());
    for (id, rfq_id, vendor, delivery_days, payment_days, warranty_months, submitted_at) in headers
    {
        let mut statement = connection.prepare("SELECT item_id,unit_price_paise,gst_percent FROM bid_lines WHERE bid_id=?1 ORDER BY item_id")?;
        let lines = statement
            .query_map([&id], |row| {
                Ok(BidLine {
                    item_id: row.get(0)?,
                    unit_price_paise: row.get(1)?,
                    gst_percent: row.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        bids.push(Bid {
            id,
            rfq_id,
            vendor,
            delivery_days,
            payment_days,
            warranty_months,
            submitted_at,
            lines,
        });
    }
    Ok(bids)
}

pub fn audit_events(
    connection: &Connection,
    rfq_id: &str,
) -> rusqlite::Result<Vec<serde_json::Value>> {
    let mut statement = connection.prepare("SELECT actor,action,detail_json,created_at FROM audit_events WHERE rfq_id=?1 ORDER BY created_at DESC,id DESC")?;
    statement.query_map([rfq_id], |row| {
        let detail: String = row.get(2)?;
        Ok(serde_json::json!({"actor": row.get::<_,String>(0)?, "action": row.get::<_,String>(1)?, "detail": serde_json::from_str::<serde_json::Value>(&detail).unwrap_or(serde_json::Value::Null), "created_at": row.get::<_,i64>(3)?}))
    })?.collect()
}

pub fn record_event(
    connection: &Connection,
    rfq_id: &str,
    actor: &str,
    action: &str,
    detail: &serde_json::Value,
) -> rusqlite::Result<()> {
    let payload = serde_json::to_string(detail).unwrap_or_else(|_| "{}".into());
    connection.execute("INSERT INTO audit_events(rfq_id,actor,action,detail_json,created_at) VALUES (?1,?2,?3,?4,?5)", params![rfq_id,actor,action,payload,now_unix()])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_seed_is_fictional_and_has_an_open_sealed_request() {
        let connection = Connection::open_in_memory().unwrap();
        initialize(&connection).unwrap();
        let rfqs = list_rfqs(&connection).unwrap();
        assert_eq!(rfqs.len(), 3);
        let open = rfqs.iter().find(|rfq| rfq.status == "OPEN").unwrap();
        assert!(open.closes_at > now_unix());
        assert_eq!(vendors(&connection).unwrap().len(), 4);
        assert_eq!(bids_for(&connection, &open.id).unwrap().len(), 2);
        let closed = rfqs.iter().find(|rfq| rfq.status == "CLOSED").unwrap();
        let flags = crate::domain::detect_anomalies(
            closed,
            &items_for(&connection, &closed.id).unwrap(),
            &bids_for(&connection, &closed.id).unwrap(),
        );
        assert_eq!(
            flags
                .iter()
                .filter(|flag| flag.code == "COLLUSION_SUSPECT")
                .count(),
            2
        );
    }
}

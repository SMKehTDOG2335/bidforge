use bidforge::{
    store,
    web::{self, AppState},
};
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("BIDFORGE_UAT_MODE").as_deref() == Ok("true") {
        let username = std::env::var("BIDFORGE_UAT_USER")?;
        let password = std::env::var("BIDFORGE_UAT_PASSWORD")?;
        if username.is_empty() || password.len() < 16 || username.contains(':') {
            return Err("UAT requires a non-empty username (without ':') and a password of at least 16 bytes".into());
        }
    }
    let database_path = std::env::var_os("BIDFORGE_DB")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("data/bidforge.sqlite3"));
    let connection: Connection = store::open_database(&database_path)?;
    let state = AppState {
        connection: Arc::new(Mutex::new(connection)),
    };
    let app = web::app(state);
    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);
    let host = std::env::var("BIDFORGE_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let address = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("BidForge listening on http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}

//! HTTP boundary: demo roles, input validation, sealed-bid redaction, and actions.

use crate::domain::{self, Bid, BidLine, BidStatus, Rfq, Weights};
use crate::store;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub connection: Arc<Mutex<Connection>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Role {
    Buyer,
    Vendor,
}

#[derive(Clone, Debug)]
struct Viewer {
    role: Role,
    vendor_id: Option<String>,
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/static/app.css", get(styles))
        .route("/static/app.js", get(script))
        .route("/favicon.svg", get(favicon))
        .route("/healthz", get(|| async { "ok" }))
        .route("/api/bootstrap", get(bootstrap))
        .route("/api/role", post(set_role))
        .route("/api/rfqs/{id}", get(rfq_detail))
        .route(
            "/api/rfqs/{id}/evaluation",
            get(evaluation).post(recalculate),
        )
        .route("/api/rfqs/{id}/close", post(close_rfq))
        .route("/api/rfqs/{id}/award", post(award))
        .route("/api/rfqs/{id}/bids", get(rfq_bids).post(submit_bid))
        .with_state(state)
        .layer(middleware::from_fn(uat_auth))
        .layer(middleware::from_fn(security_headers))
}

async fn uat_auth(request: Request<Body>, next: Next) -> Response {
    if request.uri().path() == "/healthz" && request.method() == axum::http::Method::GET {
        return next.run(request).await;
    }
    if std::env::var("BIDFORGE_UAT_MODE").as_deref() != Ok("true") {
        return next.run(request).await;
    }
    let (Ok(username), Ok(password)) = (
        std::env::var("BIDFORGE_UAT_USER"),
        std::env::var("BIDFORGE_UAT_PASSWORD"),
    ) else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "UAT access is not configured",
        )
            .into_response();
    };
    let authenticated = request
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .is_some_and(|header| authorization_matches(header, &username, &password));
    if !authenticated {
        return auth_required();
    }
    next.run(request).await
}

fn authorization_matches(header: &HeaderValue, username: &str, password: &str) -> bool {
    let Some(credentials) = header
        .to_str()
        .ok()
        .and_then(|value| value.strip_prefix("Basic "))
        .and_then(|value| base64::engine::general_purpose::STANDARD.decode(value).ok())
        .and_then(|value| String::from_utf8(value).ok())
    else {
        return false;
    };
    let Some((provided_user, provided_password)) = credentials.split_once(':') else {
        return false;
    };
    constant_time_equal(provided_user.as_bytes(), username.as_bytes())
        && constant_time_equal(provided_password.as_bytes(), password.as_bytes())
}

fn constant_time_equal(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |= usize::from(
            left.get(index).copied().unwrap_or(0) ^ right.get(index).copied().unwrap_or(0),
        );
    }
    difference == 0
}

fn auth_required() -> Response {
    let mut response = (StatusCode::UNAUTHORIZED, "UAT credentials required").into_response();
    response.headers_mut().insert(
        axum::http::header::WWW_AUTHENTICATE,
        HeaderValue::from_static("Basic realm=\"BidForge UAT\", charset=\"UTF-8\""),
    );
    response
}

async fn security_headers(request: Request<Body>, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    headers.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    headers.insert("x-frame-options", HeaderValue::from_static("DENY"));
    headers.insert("content-security-policy", HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'"));
    response
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}
async fn styles() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../static/app.css"),
    )
}
async fn script() -> impl IntoResponse {
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/javascript; charset=utf-8",
        )],
        include_str!("../static/app.js"),
    )
}
async fn favicon() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "image/svg+xml")],
        include_str!("../static/favicon.svg"),
    )
}

fn error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({"error": message.into()}))).into_response()
}

#[allow(clippy::result_large_err)]
fn lock(state: &AppState) -> Result<std::sync::MutexGuard<'_, Connection>, Response> {
    state.connection.lock().map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Database lock unavailable",
        )
    })
}

fn viewer(headers: &HeaderMap) -> Viewer {
    let cookie = headers
        .get(axum::http::header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let values: std::collections::HashMap<&str, &str> = cookie
        .split(';')
        .filter_map(|pair| pair.trim().split_once('='))
        .collect();
    let role = if values.get("bf_role") == Some(&"vendor") {
        Role::Vendor
    } else {
        Role::Buyer
    };
    let vendor_id = values
        .get("bf_vendor_id")
        .filter(|id| !id.is_empty())
        .map(|id| (*id).to_owned());
    Viewer { role, vendor_id }
}

fn list_bids_for_viewer(rfq: &Rfq, bids: &[Bid], user: &Viewer) -> Vec<Value> {
    if user.role == Role::Vendor {
        return bids
            .iter()
            .filter(|bid| user.vendor_id.as_deref() == Some(bid.vendor.id.as_str()))
            .map(|bid| json!(bid))
            .collect();
    }
    if rfq.status != "CLOSED" && rfq.status != "AWARDED" {
        return bids
            .iter()
            .map(|bid| {
                json!({
                    "bid_id": bid.id,
                    "vendor_name": bid.vendor.name,
                    "submitted_at": bid.submitted_at,
                    "sealed": true
                })
            })
            .collect();
    }
    bids.iter().map(|bid| json!(bid)).collect()
}

async fn bootstrap(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let rfqs = match store::list_rfqs(&connection) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load requests"),
    };
    let vendors = match store::vendors(&connection) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load vendors"),
    };
    let user = viewer(&headers);
    Json(json!({"rfqs": rfqs, "vendors": vendors, "role": if user.role == Role::Buyer {"buyer"} else {"vendor"}, "vendor_id": user.vendor_id})).into_response()
}

#[derive(Deserialize)]
struct RolePayload {
    role: String,
    vendor_id: Option<String>,
}

async fn set_role(State(state): State<AppState>, Json(payload): Json<RolePayload>) -> Response {
    let role = payload.role.trim().to_ascii_lowercase();
    let vendor_id = if role == "vendor" {
        let Some(id) = payload.vendor_id.filter(|id| !id.trim().is_empty()) else {
            return error(StatusCode::BAD_REQUEST, "Choose a vendor for demo mode");
        };
        let connection = match lock(&state) {
            Ok(connection) => connection,
            Err(response) => return response,
        };
        match connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM vendors WHERE id=?1)",
            [&id],
            |row| row.get::<_, bool>(0),
        ) {
            Ok(true) => Some(id),
            Ok(false) => return error(StatusCode::BAD_REQUEST, "Unknown demo vendor"),
            Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not check vendor"),
        }
    } else if role == "buyer" {
        None
    } else {
        return error(StatusCode::BAD_REQUEST, "Role must be buyer or vendor");
    };
    let mut response = Json(json!({"role": role, "vendor_id": vendor_id})).into_response();
    let role_cookie = if role == "vendor" {
        "bf_role=vendor; Path=/; HttpOnly; SameSite=Lax"
    } else {
        "bf_role=buyer; Path=/; HttpOnly; SameSite=Lax"
    };
    response.headers_mut().append(
        axum::http::header::SET_COOKIE,
        HeaderValue::from_static(role_cookie),
    );
    let vendor_cookie = vendor_id
        .map(|id| format!("bf_vendor_id={id}; Path=/; HttpOnly; SameSite=Lax"))
        .unwrap_or_else(|| "bf_vendor_id=; Path=/; Max-Age=0; HttpOnly; SameSite=Lax".into());
    if let Ok(value) = HeaderValue::from_str(&vendor_cookie) {
        response
            .headers_mut()
            .append(axum::http::header::SET_COOKIE, value);
    }
    response
}

async fn rfq_detail(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let Some(rfq) = (match store::get_rfq(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    }) else {
        return error(StatusCode::NOT_FOUND, "Request not found");
    };
    let items = match store::items_for(&connection, &id) {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not load line items",
            );
        }
    };
    let bids = match store::bids_for(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load bids"),
    };
    let events = match store::audit_events(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load activity"),
    };
    Json(json!({"rfq": rfq, "items": items, "bids": list_bids_for_viewer(&rfq, &bids, &viewer(&headers)), "events": events})).into_response()
}

async fn rfq_bids(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let Some(rfq) = (match store::get_rfq(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    }) else {
        return error(StatusCode::NOT_FOUND, "Request not found");
    };
    let bids = match store::bids_for(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load bids"),
    };
    Json(json!({"bids": list_bids_for_viewer(&rfq, &bids, &viewer(&headers))})).into_response()
}

#[derive(Deserialize)]
struct EvaluationPayload {
    weights: Weights,
    #[serde(default)]
    include_held: Vec<String>,
}

#[allow(clippy::result_large_err)]
fn evaluate(
    connection: &Connection,
    id: &str,
    weights: &Weights,
    include_held: &[String],
) -> Result<Value, Response> {
    let Some(rfq) = store::get_rfq(connection, id)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"))?
    else {
        return Err(error(StatusCode::NOT_FOUND, "Request not found"));
    };
    if rfq.status != "CLOSED" && rfq.status != "AWARDED" {
        return Err(error(
            StatusCode::CONFLICT,
            "Bids are sealed until the request closes",
        ));
    }
    let items = store::items_for(connection, id).map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not load line items",
        )
    })?;
    let bids = store::bids_for(connection, id)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load bids"))?;
    let ranking = domain::score_bids(&rfq, &items, &bids, weights, include_held)
        .map_err(|message| error(StatusCode::BAD_REQUEST, message))?;
    let anomalies = domain::detect_anomalies(&rfq, &items, &bids);
    let explanation = domain::explain_winner(&ranking, &anomalies);
    serde_json::to_value(json!({"rfq": rfq, "ranking": ranking, "anomalies": anomalies, "explanation": explanation, "weights": weights})).map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Could not prepare evaluation"))
}

async fn evaluation(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if viewer(&headers).role != Role::Buyer {
        return error(
            StatusCode::FORBIDDEN,
            "Evaluation is available to the buyer role",
        );
    }
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let weights = match store::get_rfq(&connection, &id) {
        Ok(Some(rfq)) => rfq.weights,
        Ok(None) => return error(StatusCode::NOT_FOUND, "Request not found"),
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    };
    match evaluate(&connection, &id, &weights, &[]) {
        Ok(value) => Json(value).into_response(),
        Err(response) => response,
    }
}

async fn recalculate(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<EvaluationPayload>,
) -> Response {
    if viewer(&headers).role != Role::Buyer {
        return error(
            StatusCode::FORBIDDEN,
            "Evaluation is available to the buyer role",
        );
    }
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    match evaluate(&connection, &id, &payload.weights, &payload.include_held) {
        Ok(value) => Json(value).into_response(),
        Err(response) => response,
    }
}

async fn close_rfq(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if viewer(&headers).role != Role::Buyer {
        return error(StatusCode::FORBIDDEN, "Only the buyer can close a request");
    }
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let Some(rfq) = (match store::get_rfq(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    }) else {
        return error(StatusCode::NOT_FOUND, "Request not found");
    };
    if rfq.status != "OPEN" {
        return error(
            StatusCode::CONFLICT,
            "Only open requests can be closed early",
        );
    }
    let now = store::now_unix();
    let transaction = match connection.unchecked_transaction() {
        Ok(transaction) => transaction,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not start close transaction",
            );
        }
    };
    if transaction
        .execute(
            "UPDATE rfqs SET status='CLOSED',closes_at=?1 WHERE id=?2 AND status='OPEN'",
            rusqlite::params![now, id],
        )
        .is_err()
    {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not close request");
    }
    if store::record_event(
        &transaction,
        &id,
        "Buyer",
        "RFQ_CLOSED",
        &json!({"closed_early": true}),
    )
    .is_err()
    {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Request closed, but activity could not be recorded",
        );
    }
    if transaction.commit().is_err() {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not commit close transaction",
        );
    }
    Json(json!({"status":"CLOSED","closed_at":now})).into_response()
}

#[derive(Deserialize)]
struct BidInput {
    item_id: String,
    unit_price_paise: i64,
    gst_percent: u8,
}
#[derive(Deserialize)]
struct SubmitBid {
    delivery_days: u32,
    payment_days: u32,
    warranty_months: u32,
    lines: Vec<BidInput>,
}

async fn submit_bid(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<SubmitBid>,
) -> Response {
    let user = viewer(&headers);
    if user.role != Role::Vendor {
        return error(
            StatusCode::FORBIDDEN,
            "Switch to a vendor demo profile to submit a bid",
        );
    }
    let Some(vendor_id) = user.vendor_id else {
        return error(StatusCode::FORBIDDEN, "Choose a vendor demo profile first");
    };
    if payload.delivery_days == 0
        || payload.delivery_days > 365
        || payload.payment_days > 365
        || payload.warranty_months > 120
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Delivery, payment, or warranty values are outside supported limits",
        );
    }
    let mut connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let Some(rfq) = (match store::get_rfq(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    }) else {
        return error(StatusCode::NOT_FOUND, "Request not found");
    };
    if rfq.status != "OPEN" || rfq.closes_at <= store::now_unix() {
        return error(
            StatusCode::CONFLICT,
            "This request is closed; bids can no longer be edited",
        );
    }
    let items = match store::items_for(&connection, &id) {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not load line items",
            );
        }
    };
    let item_ids: HashSet<&str> = items.iter().map(|item| item.id.as_str()).collect();
    let submitted_ids: HashSet<&str> = payload
        .lines
        .iter()
        .map(|line| line.item_id.as_str())
        .collect();
    if payload.lines.len() != items.len()
        || submitted_ids.len() != payload.lines.len()
        || submitted_ids != item_ids
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Submit exactly one price for every requested line item",
        );
    }
    let lines: Vec<BidLine> = payload
        .lines
        .iter()
        .map(|line| BidLine {
            item_id: line.item_id.clone(),
            unit_price_paise: line.unit_price_paise,
            gst_percent: line.gst_percent,
        })
        .collect();
    let bid = Bid {
        id: "validation".into(),
        rfq_id: id.clone(),
        vendor: crate::domain::Vendor {
            id: vendor_id.clone(),
            name: "Demo vendor".into(),
            city: String::new(),
            rating: 0.0,
            on_time_rate: 0.0,
        },
        delivery_days: payload.delivery_days,
        payment_days: payload.payment_days,
        warranty_months: payload.warranty_months,
        submitted_at: store::now_unix(),
        lines: lines.clone(),
    };
    if let Err(message) = domain::compute_total(&bid, &items) {
        return error(StatusCode::BAD_REQUEST, message);
    }
    let existing = match connection
        .query_row(
            "SELECT id FROM bids WHERE rfq_id=?1 AND vendor_id=?2",
            rusqlite::params![id, vendor_id],
            |row| row.get::<_, String>(0),
        )
        .optional()
    {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not check existing bid",
            );
        }
    };
    let bid_id = existing
        .clone()
        .unwrap_or_else(|| format!("bid-{id}-{vendor_id}"));
    let submitted_at = store::now_unix();
    let transaction = match connection.transaction() {
        Ok(transaction) => transaction,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not start bid transaction",
            );
        }
    };
    if transaction.execute("INSERT INTO bids(id,rfq_id,vendor_id,delivery_days,payment_days,warranty_months,submitted_at) VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(rfq_id,vendor_id) DO UPDATE SET delivery_days=excluded.delivery_days,payment_days=excluded.payment_days,warranty_months=excluded.warranty_months,submitted_at=excluded.submitted_at", rusqlite::params![bid_id,id,vendor_id,payload.delivery_days,payload.payment_days,payload.warranty_months,submitted_at]).is_err() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not save bid");
    }
    if transaction
        .execute("DELETE FROM bid_lines WHERE bid_id=?1", [&bid_id])
        .is_err()
    {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not replace bid lines",
        );
    }
    for line in &lines {
        if transaction.execute("INSERT INTO bid_lines(bid_id,item_id,unit_price_paise,gst_percent) VALUES (?1,?2,?3,?4)", rusqlite::params![bid_id,line.item_id,line.unit_price_paise,line.gst_percent]).is_err() {
            return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not save bid line");
        }
    }
    let event = if existing.is_some() {
        "BID_UPDATED"
    } else {
        "BID_SUBMITTED"
    };
    if store::record_event(
        &transaction,
        &id,
        &vendor_id,
        event,
        &json!({"bid_id":bid_id}),
    )
    .is_err()
    {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not record bid activity",
        );
    }
    if transaction.commit().is_err() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not commit bid");
    }
    Json(json!({"bid_id":bid_id,"submitted_at":submitted_at,"message":"Your sealed bid has been saved."})).into_response()
}

#[derive(Deserialize)]
struct AwardPayload {
    bid_id: String,
    confirm_vendor: Option<String>,
}

async fn award(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<AwardPayload>,
) -> Response {
    if viewer(&headers).role != Role::Buyer {
        return error(StatusCode::FORBIDDEN, "Only the buyer can award a request");
    }
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let Some(rfq) = (match store::get_rfq(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    }) else {
        return error(StatusCode::NOT_FOUND, "Request not found");
    };
    if rfq.status != "CLOSED" {
        return error(StatusCode::CONFLICT, "Only closed requests can be awarded");
    }
    let items = match store::items_for(&connection, &id) {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not load line items",
            );
        }
    };
    let bids = match store::bids_for(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load bids"),
    };
    let ranked = match domain::score_bids(&rfq, &items, &bids, &rfq.weights, &[]) {
        Ok(value) => value,
        Err(message) => return error(StatusCode::BAD_REQUEST, message),
    };
    let Some(selected) = ranked.iter().find(|row| row.bid.id == payload.bid_id) else {
        return error(
            StatusCode::BAD_REQUEST,
            "Selected bid does not belong to this request",
        );
    };
    if selected.status != BidStatus::Ranked {
        return error(
            StatusCode::CONFLICT,
            "Only complete, eligible bids can be awarded",
        );
    }
    let anomalies = domain::detect_anomalies(&rfq, &items, &bids);
    let critical = anomalies
        .iter()
        .any(|flag| flag.bid_id == payload.bid_id && flag.severity == "CRITICAL");
    if critical && payload.confirm_vendor.as_deref() != Some(selected.bid.vendor.name.as_str()) {
        return (StatusCode::CONFLICT, Json(json!({"error":"This bid has a critical check. Confirm the vendor name to proceed.","confirmation_required":true,"vendor_name":selected.bid.vendor.name}))).into_response();
    }
    let snapshot = json!({"bid_id":selected.bid.id,"vendor":selected.bid.vendor.name,"score":selected.score,"total_paise":selected.total_paise,"scores":selected.scores,"anomalies":anomalies.iter().filter(|flag| flag.bid_id == payload.bid_id).collect::<Vec<_>>()});
    let transaction = match connection.unchecked_transaction() {
        Ok(transaction) => transaction,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not start award transaction",
            );
        }
    };
    if transaction
        .execute(
            "UPDATE rfqs SET status='AWARDED',awarded_bid_id=?1 WHERE id=?2 AND status='CLOSED'",
            rusqlite::params![payload.bid_id, id],
        )
        .is_err()
    {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not save award");
    }
    if store::record_event(&transaction, &id, "Buyer", "AWARDED", &snapshot).is_err() {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not record award activity",
        );
    }
    if transaction.commit().is_err() {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not commit award transaction",
        );
    }
    Json(json!({"status":"AWARDED","award":snapshot})).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_comparison_accepts_only_exact_byte_sequences() {
        assert!(constant_time_equal(b"uat-user", b"uat-user"));
        assert!(!constant_time_equal(b"uat-user", b"uat-user2"));
        assert!(!constant_time_equal(b"uat-user", b"uat-use"));
    }

    #[test]
    fn uat_basic_auth_requires_exact_user_and_password() {
        let good = HeaderValue::from_static("Basic dWF0OnBhc3N3b3Jk");
        let wrong_password = HeaderValue::from_static("Basic dWF0Ondyb25n");
        let wrong_scheme = HeaderValue::from_static("Bearer dWF0OnBhc3N3b3Jk");
        assert!(authorization_matches(&good, "uat", "password"));
        assert!(!authorization_matches(&wrong_password, "uat", "password"));
        assert!(!authorization_matches(&wrong_scheme, "uat", "password"));
    }

    fn demo_bid(id: &str) -> Bid {
        Bid {
            id: id.into(),
            rfq_id: "r2".into(),
            vendor: crate::domain::Vendor {
                id: "v1".into(),
                name: "Juniper".into(),
                city: "Pune".into(),
                rating: 4.5,
                on_time_rate: 0.9,
            },
            delivery_days: 5,
            payment_days: 30,
            warranty_months: 12,
            submitted_at: 123,
            lines: vec![BidLine {
                item_id: "i".into(),
                unit_price_paise: 500_000,
                gst_percent: 18,
            }],
        }
    }

    #[test]
    fn buyer_never_receives_bid_prices_before_close() {
        let mut rfq = Rfq {
            id: "r2".into(),
            code: "R2".into(),
            title: "Open".into(),
            category: "Desk".into(),
            budget_paise: 1_000_000,
            status: "OPEN".into(),
            closes_at: i64::MAX,
            delivery_days: 10,
            weights: Weights::default(),
            awarded_bid_id: None,
        };
        let bids = vec![demo_bid("b1")];
        let result = list_bids_for_viewer(
            &rfq,
            &bids,
            &Viewer {
                role: Role::Buyer,
                vendor_id: None,
            },
        );
        let serialized = serde_json::to_string(&result).unwrap();
        assert!(serialized.contains("sealed"));
        assert!(!serialized.contains("unit_price_paise"));
        assert!(!serialized.contains("500000"));
        rfq.status = "CLOSED".into();
        let result = list_bids_for_viewer(
            &rfq,
            &bids,
            &Viewer {
                role: Role::Buyer,
                vendor_id: None,
            },
        );
        assert!(
            serde_json::to_string(&result)
                .unwrap()
                .contains("unit_price_paise")
        );
    }

    #[test]
    fn vendor_receives_only_their_own_bid() {
        let rfq = Rfq {
            id: "r2".into(),
            code: "R2".into(),
            title: "Open".into(),
            category: "Desk".into(),
            budget_paise: 1_000_000,
            status: "CLOSED".into(),
            closes_at: 0,
            delivery_days: 10,
            weights: Weights::default(),
            awarded_bid_id: None,
        };
        let bids = vec![demo_bid("b1"), {
            let mut other = demo_bid("b2");
            other.vendor.id = "v2".into();
            other.vendor.name = "Coastal".into();
            other
        }];
        let result = list_bids_for_viewer(
            &rfq,
            &bids,
            &Viewer {
                role: Role::Vendor,
                vendor_id: Some("v2".into()),
            },
        );
        assert_eq!(result.len(), 1);
        assert!(result[0].to_string().contains("Coastal"));
    }
}

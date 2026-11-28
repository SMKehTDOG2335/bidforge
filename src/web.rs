//! HTTP boundary: session auth, ownership checks, input validation, and sealed-bid actions.

use crate::auth::{self, Account};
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

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/static/app.css", get(styles))
        .route("/static/app.js", get(script))
        .route("/favicon.svg", get(favicon))
        .route("/healthz", get(|| async { "ok" }))
        .route("/api/auth/me", get(auth_me))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/bootstrap", get(bootstrap))
        .route("/api/rfqs", post(create_rfq))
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

fn session_token(headers: &HeaderMap) -> Option<String> {
    let cookie = headers
        .get(axum::http::header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    cookie.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        (name == "bidforge_session" && !value.is_empty()).then(|| value.to_owned())
    })
}

#[allow(clippy::result_large_err)]
fn viewer(connection: &Connection, headers: &HeaderMap) -> Result<Account, Response> {
    let Some(token) = session_token(headers) else {
        return Err(error(StatusCode::UNAUTHORIZED, "Sign in to continue"));
    };
    auth::account_for_session(connection, &token, store::now_unix())
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Could not check session"))?
        .ok_or_else(|| {
            error(
                StatusCode::UNAUTHORIZED,
                "Your session expired. Sign in again.",
            )
        })
}

fn set_session_cookie(response: &mut Response, headers: &HeaderMap, token: &str) {
    let secure = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.eq_ignore_ascii_case("https"));
    let secure_attribute = if secure { "; Secure" } else { "" };
    if let Ok(value) = HeaderValue::from_str(&format!(
        "bidforge_session={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age=1209600{secure_attribute}"
    )) {
        response
            .headers_mut()
            .append(axum::http::header::SET_COOKIE, value);
    }
}

fn clear_session_cookie(response: &mut Response, headers: &HeaderMap) {
    let secure = headers
        .get("x-forwarded-proto")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.eq_ignore_ascii_case("https"));
    let secure_attribute = if secure { "; Secure" } else { "" };
    if let Ok(value) = HeaderValue::from_str(&format!(
        "bidforge_session=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0{secure_attribute}"
    )) {
        response
            .headers_mut()
            .append(axum::http::header::SET_COOKIE, value);
    }
}

fn list_bids_for_viewer(rfq: &Rfq, bids: &[Bid], user: &Account) -> Vec<Value> {
    if user.role == "vendor" {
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

fn list_events_for_viewer(events: Vec<Value>, user: &Account, is_participant: bool) -> Vec<Value> {
    if user.role == "vendor" {
        return events
            .into_iter()
            .map(|event| {
                let public_detail = if is_participant && event["action"] == "AWARDED" {
                    event["detail"]
                        .get("decision_note")
                        .filter(|note| note.is_string())
                        .map(|note| json!({"decision_note": note}))
                        .unwrap_or(Value::Null)
                } else {
                    Value::Null
                };
                json!({
                    "actor": event["actor"],
                    "action": event["action"],
                    "detail": public_detail,
                    "created_at": event["created_at"]
                })
            })
            .collect();
    }
    events
}

#[derive(Deserialize)]
struct RegisterPayload {
    display_name: String,
    company_name: String,
    email: String,
    password: String,
    role: String,
    #[serde(default)]
    city: String,
}

#[derive(Deserialize)]
struct LoginPayload {
    email: String,
    password: String,
}

fn valid_email(email: &str) -> bool {
    if email.len() > 254 || email.bytes().any(|byte| byte.is_ascii_whitespace()) {
        return false;
    }
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && local.len() <= 64
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

fn nonempty_text(value: &str, min: usize, max: usize) -> bool {
    let value = value.trim();
    let count = value.chars().count();
    count >= min && count <= max && !value.chars().any(char::is_control)
}

fn public_account(account: &Account) -> Value {
    json!({
        "id": account.id,
        "email": account.email,
        "display_name": account.display_name,
        "company_name": account.company_name,
        "role": account.role,
        "vendor_id": account.vendor_id
    })
}

async fn auth_me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    match viewer(&connection, &headers) {
        Ok(account) => Json(json!({"account": public_account(&account)})).into_response(),
        Err(response) => response,
    }
}

async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RegisterPayload>,
) -> Response {
    let role = payload.role.trim().to_ascii_lowercase();
    let email = payload.email.trim().to_ascii_lowercase();
    if role != "buyer" && role != "vendor" {
        return error(StatusCode::BAD_REQUEST, "Choose a buyer or vendor account");
    }
    if !nonempty_text(&payload.display_name, 2, 80)
        || !nonempty_text(&payload.company_name, 2, 120)
        || !valid_email(&email)
        || payload.password.chars().count() < 12
        || payload.password.chars().count() > 128
        || payload.password.chars().any(char::is_control)
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Enter a name, organization, valid email, and password of 12 to 128 characters",
        );
    }
    if role == "vendor" && !nonempty_text(&payload.city, 2, 80) {
        return error(StatusCode::BAD_REQUEST, "Enter your business location");
    }
    let (salt, password_hash) = match auth::password_digest(payload.password.as_bytes()) {
        Ok(value) => value,
        Err(message) => return error(StatusCode::INTERNAL_SERVER_ERROR, message),
    };
    let account_id = match auth::random_token() {
        Ok(value) => format!("a-{value}"),
        Err(message) => return error(StatusCode::INTERNAL_SERVER_ERROR, message),
    };
    let vendor_id = if role == "vendor" {
        match auth::random_token() {
            Ok(value) => Some(format!("v-{value}")),
            Err(message) => return error(StatusCode::INTERNAL_SERVER_ERROR, message),
        }
    } else {
        None
    };
    let session = match auth::random_token() {
        Ok(value) => value,
        Err(message) => return error(StatusCode::INTERNAL_SERVER_ERROR, message),
    };
    let mut connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let transaction = match connection.transaction() {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not start account creation",
            );
        }
    };
    let exists = match transaction.query_row(
        "SELECT EXISTS(SELECT 1 FROM accounts WHERE email=?1)",
        [&email],
        |row| row.get::<_, bool>(0),
    ) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not check email"),
    };
    if exists {
        return error(
            StatusCode::CONFLICT,
            "An account with this email already exists",
        );
    }
    if transaction.execute(
        "INSERT INTO accounts(id,email,display_name,company_name,role,password_salt,password_hash,created_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        rusqlite::params![account_id, email, payload.display_name.trim(), payload.company_name.trim(), role, salt.as_slice(), password_hash.as_slice(), store::now_unix()],
    ).is_err() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not create account");
    }
    if let Some(id) = &vendor_id
        && transaction.execute(
            "INSERT INTO vendors(id,name,city,rating,on_time_rate,account_id) VALUES (?1,?2,?3,0,0,?4)",
            rusqlite::params![id, payload.company_name.trim(), payload.city.trim(), account_id],
        ).is_err() {
            return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not create vendor profile");
    }
    if auth::create_session(&transaction, &account_id, &session, store::now_unix()).is_err()
        || transaction.commit().is_err()
    {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not finish account creation",
        );
    }
    let account = Account {
        id: account_id,
        email,
        display_name: payload.display_name.trim().to_owned(),
        company_name: payload.company_name.trim().to_owned(),
        role,
        vendor_id,
    };
    let mut response = Json(json!({"account": public_account(&account)})).into_response();
    set_session_cookie(&mut response, &headers, &session);
    response
}

async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<LoginPayload>,
) -> Response {
    let email = payload.email.trim().to_ascii_lowercase();
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let Some(credentials) = (match auth::account_credentials(&connection, &email) {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not look up account",
            );
        }
    }) else {
        // Keep unknown-account login attempts on the same expensive path as bad passwords.
        // This reduces the timing signal that could otherwise reveal registered email addresses.
        let dummy_salt = [0_u8; 16];
        let dummy_hash = [0_u8; 32];
        let _ = auth::verify_password(payload.password.as_bytes(), &dummy_salt, &dummy_hash);
        return error(StatusCode::UNAUTHORIZED, "Email or password is incorrect");
    };
    if !auth::verify_password(
        payload.password.as_bytes(),
        &credentials.salt,
        &credentials.password_hash,
    ) {
        return error(StatusCode::UNAUTHORIZED, "Email or password is incorrect");
    }
    let session = match auth::random_token() {
        Ok(value) => value,
        Err(message) => return error(StatusCode::INTERNAL_SERVER_ERROR, message),
    };
    if auth::create_session(
        &connection,
        &credentials.account.id,
        &session,
        store::now_unix(),
    )
    .is_err()
    {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not create session",
        );
    }
    let mut response =
        Json(json!({"account": public_account(&credentials.account)})).into_response();
    set_session_cookie(&mut response, &headers, &session);
    response
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(token) = session_token(&headers) {
        let connection = match lock(&state) {
            Ok(connection) => connection,
            Err(response) => return response,
        };
        if auth::delete_session(&connection, &token).is_err() {
            return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not end session");
        }
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    clear_session_cookie(&mut response, &headers);
    response
}

#[derive(Deserialize)]
struct CreateItem {
    product: String,
    quantity: u32,
    unit: String,
    expected_gst: u8,
}

#[derive(Deserialize)]
struct CreateRfq {
    title: String,
    category: String,
    budget_paise: i64,
    closes_in_hours: u32,
    delivery_days: u32,
    weights: Weights,
    items: Vec<CreateItem>,
}

async fn create_rfq(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateRfq>,
) -> Response {
    let mut connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let user = match viewer(&connection, &headers) {
        Ok(user) if user.role == "buyer" => user,
        Ok(_) => {
            return error(
                StatusCode::FORBIDDEN,
                "Only buyer accounts can publish requests",
            );
        }
        Err(response) => return response,
    };
    if !nonempty_text(&payload.title, 4, 120)
        || !nonempty_text(&payload.category, 2, 60)
        || payload.budget_paise <= 0
        || payload.budget_paise > 1_000_000_000_000_000
        || !(1..=2_160).contains(&payload.closes_in_hours)
        || !(1..=365).contains(&payload.delivery_days)
        || payload.items.is_empty()
        || payload.items.len() > 30
        || payload.weights.validate().is_err()
    {
        return error(
            StatusCode::BAD_REQUEST,
            "Check the request details, deadline, budget, items, and scoring weights",
        );
    }
    if payload.items.iter().any(|item| {
        !nonempty_text(&item.product, 2, 120)
            || !nonempty_text(&item.unit, 1, 20)
            || item.quantity == 0
            || item.quantity > 1_000_000
            || item.expected_gst > 28
    }) {
        return error(
            StatusCode::BAD_REQUEST,
            "Each item needs a name, unit, valid quantity, and GST rate up to 28%",
        );
    }
    let unique = match auth::random_token() {
        Ok(value) => value,
        Err(message) => return error(StatusCode::INTERNAL_SERVER_ERROR, message),
    };
    let id = format!("rfq-{unique}");
    let code = format!("RFQ-{}", unique[..8].to_ascii_uppercase());
    let now = store::now_unix();
    let Some(closes_at) = now.checked_add(i64::from(payload.closes_in_hours) * 3_600) else {
        return error(
            StatusCode::BAD_REQUEST,
            "Deadline is outside supported limits",
        );
    };
    let weights_json = match serde_json::to_string(&payload.weights) {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not prepare request",
            );
        }
    };
    let transaction = match connection.transaction() {
        Ok(value) => value,
        Err(_) => {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not start request creation",
            );
        }
    };
    if transaction.execute(
        "INSERT INTO rfqs(id,code,title,category,budget_paise,status,closes_at,delivery_days,weights_json,buyer_account_id) VALUES (?1,?2,?3,?4,?5,'OPEN',?6,?7,?8,?9)",
        rusqlite::params![id, code, payload.title.trim(), payload.category.trim(), payload.budget_paise, closes_at, payload.delivery_days, weights_json, user.id],
    ).is_err() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not publish request");
    }
    let mut items = Vec::with_capacity(payload.items.len());
    for (index, item) in payload.items.iter().enumerate() {
        let item_id = format!("{id}-{}", index + 1);
        if transaction.execute(
            "INSERT INTO items(id,rfq_id,product,quantity,unit,expected_gst) VALUES (?1,?2,?3,?4,?5,?6)",
            rusqlite::params![item_id, id, item.product.trim(), item.quantity, item.unit.trim(), item.expected_gst],
        ).is_err() {
            return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not save request items");
        }
        items.push(json!({"id":item_id,"product":item.product.trim(),"quantity":item.quantity,"unit":item.unit.trim(),"expected_gst":item.expected_gst}));
    }
    if store::record_event(
        &transaction,
        &id,
        &user.company_name,
        "RFQ_PUBLISHED",
        &json!({"code":code}),
    )
    .is_err()
        || transaction.commit().is_err()
    {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not finish publishing request",
        );
    }
    Json(json!({
        "rfq": {
            "id": id,
            "code": code,
            "title": payload.title.trim(),
            "category": payload.category.trim(),
            "budget_paise": payload.budget_paise,
            "status": "OPEN",
            "closes_at": closes_at,
            "delivery_days": payload.delivery_days,
            "weights": payload.weights,
            "awarded_bid_id": null
        },
        "items": items
    }))
    .into_response()
}

async fn bootstrap(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let user = match viewer(&connection, &headers) {
        Ok(user) => user,
        Err(response) => return response,
    };
    let rfqs = match store::list_rfqs(&connection) {
        Ok(value) => value
            .into_iter()
            .filter(|rfq| can_view_rfq(&connection, &rfq.id, &rfq.status, &user))
            .collect::<Vec<_>>(),
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load requests"),
    };
    let vendors = match store::vendors(&connection) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load vendors"),
    };
    Json(json!({"rfqs": rfqs, "vendors": vendors, "account": public_account(&user)}))
        .into_response()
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
    let user = match viewer(&connection, &headers) {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(rfq) = (match store::get_rfq(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    }) else {
        return error(StatusCode::NOT_FOUND, "Request not found");
    };
    if !can_view_rfq(&connection, &id, &rfq.status, &user) {
        return error(StatusCode::NOT_FOUND, "Request not found");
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
    let events = match store::audit_events(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load activity"),
    };
    let is_participant = user
        .vendor_id
        .as_deref()
        .is_some_and(|vendor_id| bids.iter().any(|bid| bid.vendor.id == vendor_id));
    Json(json!({"rfq": rfq, "items": items, "bids": list_bids_for_viewer(&rfq, &bids, &user), "events": list_events_for_viewer(events, &user, is_participant), "can_manage": owns_rfq(&connection, &id, &user)})).into_response()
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
    let user = match viewer(&connection, &headers) {
        Ok(user) => user,
        Err(response) => return response,
    };
    let Some(rfq) = (match store::get_rfq(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load request"),
    }) else {
        return error(StatusCode::NOT_FOUND, "Request not found");
    };
    if !can_view_rfq(&connection, &id, &rfq.status, &user) {
        return error(StatusCode::NOT_FOUND, "Request not found");
    }
    let bids = match store::bids_for(&connection, &id) {
        Ok(value) => value,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "Could not load bids"),
    };
    Json(json!({"bids": list_bids_for_viewer(&rfq, &bids, &user)})).into_response()
}

fn can_view_rfq(connection: &Connection, id: &str, status: &str, user: &Account) -> bool {
    if status == "DRAFT" && user.role == "vendor" {
        return false;
    }
    if user.role == "vendor" {
        return true;
    }
    match connection
        .query_row(
            "SELECT buyer_account_id FROM rfqs WHERE id=?1",
            [id],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()
    {
        Ok(Some(Some(owner))) => owner == user.id,
        // Seed requests have no account owner and are shared, read-only examples.
        Ok(Some(None)) => true,
        Ok(None) | Err(_) => false,
    }
}

fn owns_rfq(connection: &Connection, id: &str, user: &Account) -> bool {
    user.role == "buyer"
        && connection
            .query_row(
                "SELECT buyer_account_id=?2 FROM rfqs WHERE id=?1",
                rusqlite::params![id, user.id],
                |row| row.get::<_, bool>(0),
            )
            .unwrap_or(false)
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
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let user = match viewer(&connection, &headers) {
        Ok(user) if user.role == "buyer" => user,
        Ok(_) => {
            return error(
                StatusCode::FORBIDDEN,
                "Evaluation is available to buyer accounts",
            );
        }
        Err(response) => return response,
    };
    if !can_view_rfq(&connection, &id, "CLOSED", &user) {
        return error(StatusCode::NOT_FOUND, "Request not found");
    }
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
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let user = match viewer(&connection, &headers) {
        Ok(user) if user.role == "buyer" => user,
        Ok(_) => {
            return error(
                StatusCode::FORBIDDEN,
                "Evaluation is available to buyer accounts",
            );
        }
        Err(response) => return response,
    };
    if !can_view_rfq(&connection, &id, "CLOSED", &user) {
        return error(StatusCode::NOT_FOUND, "Request not found");
    }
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
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let user = match viewer(&connection, &headers) {
        Ok(user) if user.role == "buyer" => user,
        Ok(_) => {
            return error(
                StatusCode::FORBIDDEN,
                "Only buyer accounts can close requests",
            );
        }
        Err(response) => return response,
    };
    if !owns_rfq(&connection, &id, &user) {
        return error(StatusCode::NOT_FOUND, "Request not found");
    }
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
        &user.company_name,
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
    let user = match viewer(&connection, &headers) {
        Ok(user) if user.role == "vendor" => user,
        Ok(_) => {
            return error(
                StatusCode::FORBIDDEN,
                "Only vendor accounts can submit bids",
            );
        }
        Err(response) => return response,
    };
    let Some(vendor_id) = user.vendor_id.clone() else {
        return error(StatusCode::FORBIDDEN, "Vendor profile is missing");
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
        &user.company_name,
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
    decision_note: String,
}

async fn award(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
    Json(payload): Json<AwardPayload>,
) -> Response {
    let connection = match lock(&state) {
        Ok(connection) => connection,
        Err(response) => return response,
    };
    let user = match viewer(&connection, &headers) {
        Ok(user) if user.role == "buyer" => user,
        Ok(_) => {
            return error(
                StatusCode::FORBIDDEN,
                "Only buyer accounts can award requests",
            );
        }
        Err(response) => return response,
    };
    if !nonempty_text(&payload.decision_note, 10, 500) {
        return error(
            StatusCode::BAD_REQUEST,
            "Add an award rationale of 10 to 500 characters for participating vendors",
        );
    }
    if !owns_rfq(&connection, &id, &user) {
        return error(StatusCode::NOT_FOUND, "Request not found");
    }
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
    let snapshot = json!({"bid_id":selected.bid.id,"vendor":selected.bid.vendor.name,"score":selected.score,"total_paise":selected.total_paise,"scores":selected.scores,"decision_note":payload.decision_note.trim(),"anomalies":anomalies.iter().filter(|flag| flag.bid_id == payload.bid_id).collect::<Vec<_>>()});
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
    if store::record_event(&transaction, &id, &user.company_name, "AWARDED", &snapshot).is_err() {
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
    use axum::body::{Body, to_bytes};
    use axum::http::{Method, Request};
    use tower::ServiceExt;

    fn test_app() -> Router {
        let connection = Connection::open_in_memory().unwrap();
        store::initialize(&connection).unwrap();
        app(AppState {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    async fn call(
        app: &Router,
        method: Method,
        path: &str,
        cookie: Option<&str>,
        body: Value,
    ) -> Response {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json");
        if let Some(cookie) = cookie {
            request = request.header(axum::http::header::COOKIE, cookie);
        }
        app.clone()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap()
    }

    async fn response_json(response: Response) -> Value {
        let bytes = to_bytes(response.into_body(), 2 * 1024 * 1024)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    async fn register_account(app: &Router, role: &str, number: u8) -> String {
        let response = call(
            app,
            Method::POST,
            "/api/auth/register",
            None,
            json!({
                "display_name": format!("Person {number}"),
                "company_name": format!("Company {number}"),
                "email": format!("person{number}@example.test"),
                "password": "a long password for testing",
                "role": role,
                "city": "Pune"
            }),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        response
            .headers()
            .get(axum::http::header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned()
    }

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

    fn account(role: &str, vendor_id: Option<&str>) -> Account {
        Account {
            id: "account-1".into(),
            email: "person@example.test".into(),
            display_name: "Test Person".into(),
            company_name: "Test Company".into(),
            role: role.into(),
            vendor_id: vendor_id.map(str::to_owned),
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
        let result = list_bids_for_viewer(&rfq, &bids, &account("buyer", None));
        let serialized = serde_json::to_string(&result).unwrap();
        assert!(serialized.contains("sealed"));
        assert!(!serialized.contains("unit_price_paise"));
        assert!(!serialized.contains("500000"));
        rfq.status = "CLOSED".into();
        let result = list_bids_for_viewer(&rfq, &bids, &account("buyer", None));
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
        let result = list_bids_for_viewer(&rfq, &bids, &account("vendor", Some("v2")));
        assert_eq!(result.len(), 1);
        assert!(result[0].to_string().contains("Coastal"));
    }

    #[tokio::test]
    async fn independent_buyer_and_vendor_accounts_complete_a_sealed_bid_workflow() {
        let app = test_app();
        let unauthenticated = call(&app, Method::GET, "/api/bootstrap", None, Value::Null).await;
        assert_eq!(unauthenticated.status(), StatusCode::UNAUTHORIZED);

        let buyer = register_account(&app, "buyer", 1).await;
        let other_buyer = register_account(&app, "buyer", 2).await;
        let vendor_one = register_account(&app, "vendor", 3).await;
        let vendor_two = register_account(&app, "vendor", 4).await;
        let nonparticipant_vendor = register_account(&app, "vendor", 5).await;

        let created = response_json(
            call(
                &app,
                Method::POST,
                "/api/rfqs",
                Some(&buyer),
                json!({
                    "title": "Laptop supply for a new office",
                    "category": "IT hardware",
                    "budget_paise": 10_000_000,
                    "closes_in_hours": 24,
                    "delivery_days": 14,
                    "weights": {"price":40,"delivery":25,"quality":15,"reliability":10,"terms":10},
                    "items": [{"product":"Business laptop","quantity":1,"unit":"each","expected_gst":18}]
                }),
            )
            .await,
        )
        .await;
        let rfq_id = created["rfq"]["id"].as_str().unwrap().to_owned();
        let item_id = created["items"][0]["id"].as_str().unwrap().to_owned();
        let published_weights =
            json!({"price":40,"delivery":25,"quality":15,"reliability":10,"terms":10});
        assert_eq!(created["rfq"]["weights"], published_weights);

        let other_buyer_detail = call(
            &app,
            Method::GET,
            &format!("/api/rfqs/{rfq_id}"),
            Some(&other_buyer),
            Value::Null,
        )
        .await;
        assert_eq!(other_buyer_detail.status(), StatusCode::NOT_FOUND);

        for (cookie, price) in [(&vendor_one, 1_000_000), (&vendor_two, 1_100_000)] {
            let submitted = call(
                &app,
                Method::POST,
                &format!("/api/rfqs/{rfq_id}/bids"),
                Some(cookie),
                json!({
                    "delivery_days": 8,
                    "payment_days": 30,
                    "warranty_months": 12,
                    "lines": [{"item_id":item_id,"unit_price_paise":price,"gst_percent":18}]
                }),
            )
            .await;
            assert_eq!(submitted.status(), StatusCode::OK);
        }

        let buyer_detail = response_json(
            call(
                &app,
                Method::GET,
                &format!("/api/rfqs/{rfq_id}"),
                Some(&buyer),
                Value::Null,
            )
            .await,
        )
        .await;
        assert_eq!(buyer_detail["bids"].as_array().unwrap().len(), 2);
        let buyer_json = buyer_detail.to_string();
        assert!(buyer_json.contains("sealed"));
        assert!(!buyer_json.contains("unit_price_paise"));

        let vendor_detail = response_json(
            call(
                &app,
                Method::GET,
                &format!("/api/rfqs/{rfq_id}"),
                Some(&vendor_one),
                Value::Null,
            )
            .await,
        )
        .await;
        assert_eq!(vendor_detail["bids"].as_array().unwrap().len(), 1);
        assert_eq!(vendor_detail["bids"][0]["vendor"]["name"], "Company 3");
        assert_eq!(vendor_detail["rfq"]["weights"], published_weights);

        let closed = call(
            &app,
            Method::POST,
            &format!("/api/rfqs/{rfq_id}/close"),
            Some(&buyer),
            json!({}),
        )
        .await;
        assert_eq!(closed.status(), StatusCode::OK);
        let evaluation = response_json(
            call(
                &app,
                Method::GET,
                &format!("/api/rfqs/{rfq_id}/evaluation"),
                Some(&buyer),
                Value::Null,
            )
            .await,
        )
        .await;
        let winner_id = evaluation["ranking"][0]["bid"]["id"].as_str().unwrap();
        let invalid_award = call(
            &app,
            Method::POST,
            &format!("/api/rfqs/{rfq_id}/award"),
            Some(&buyer),
            json!({"bid_id":winner_id,"decision_note":"Too short"}),
        )
        .await;
        assert_eq!(invalid_award.status(), StatusCode::BAD_REQUEST);

        let awarded = call(
            &app,
            Method::POST,
            &format!("/api/rfqs/{rfq_id}/award"),
            Some(&buyer),
            json!({"bid_id":winner_id,"decision_note":"Selected for best overall value and delivery fit."}),
        )
        .await;
        assert_eq!(awarded.status(), StatusCode::OK);
        assert_eq!(response_json(awarded).await["status"], "AWARDED");

        let vendor_awarded_detail = response_json(
            call(
                &app,
                Method::GET,
                &format!("/api/rfqs/{rfq_id}"),
                Some(&vendor_one),
                Value::Null,
            )
            .await,
        )
        .await;
        assert!(vendor_awarded_detail.to_string().contains("AWARDED"));
        assert!(
            vendor_awarded_detail
                .to_string()
                .contains("best overall value and delivery fit")
        );
        assert!(!vendor_awarded_detail.to_string().contains("total_paise"));
        assert_eq!(vendor_awarded_detail["bids"].as_array().unwrap().len(), 1);
        assert_eq!(
            vendor_awarded_detail["bids"][0]["vendor"]["name"],
            "Company 3"
        );

        let nonparticipant_detail = response_json(
            call(
                &app,
                Method::GET,
                &format!("/api/rfqs/{rfq_id}"),
                Some(&nonparticipant_vendor),
                Value::Null,
            )
            .await,
        )
        .await;
        assert!(
            !nonparticipant_detail
                .to_string()
                .contains("best overall value and delivery fit")
        );

        let buyer_awarded_detail = response_json(
            call(
                &app,
                Method::GET,
                &format!("/api/rfqs/{rfq_id}"),
                Some(&buyer),
                Value::Null,
            )
            .await,
        )
        .await;
        assert!(buyer_awarded_detail.to_string().contains("total_paise"));
    }
}

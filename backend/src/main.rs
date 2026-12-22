use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
use uuid::Uuid;

type Err = (StatusCode, String);
type Res<T> = Result<Json<T>, Err>;

fn ise<E: std::fmt::Display>(e: E) -> Err {
    // Details stay in the server log; clients only see a generic message.
    eprintln!("internal error: {e}");
    (StatusCode::INTERNAL_SERVER_ERROR, "internal error".to_string())
}
fn bad(m: &str) -> Err {
    (StatusCode::BAD_REQUEST, m.to_string())
}
fn unauth() -> Err {
    (StatusCode::UNAUTHORIZED, "unauthorized".to_string())
}
fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

// ---------- signature check (SEP-53 signMessage format) ----------
fn verify_sig(address: &str, message: &str, sig_b64: &str) -> Result<(), String> {
    let pk = stellar_strkey::ed25519::PublicKey::from_string(address)
        .map_err(|_| "bad address".to_string())?;
    let vk = ed25519_dalek::VerifyingKey::from_bytes(&pk.0).map_err(|e| e.to_string())?;
    let raw = STANDARD.decode(sig_b64).map_err(|_| "bad signature encoding".to_string())?;
    let sig = ed25519_dalek::Signature::from_slice(&raw).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    h.update(b"Stellar Signed Message:\n");
    h.update(message.as_bytes());
    let digest = h.finalize();
    vk.verify_strict(&digest[..], &sig)
        .map_err(|_| "signature does not match".to_string())
}

async fn auth(h: &HeaderMap, db: &PgPool) -> Result<String, Err> {
    let token = h
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(unauth)?;
    sqlx::query_scalar::<_, String>("SELECT address FROM sessions WHERE token=$1 AND expires>$2")
        .bind(token)
        .bind(now())
        .fetch_optional(db)
        .await
        .map_err(ise)?
        .ok_or_else(unauth)
}

// ---------- auth routes ----------
#[derive(Deserialize)]
struct ChallengeReq {
    address: String,
}
#[derive(Serialize)]
struct ChallengeRes {
    message: String,
}

async fn challenge(State(db): State<PgPool>, Json(r): Json<ChallengeReq>) -> Res<ChallengeRes> {
    stellar_strkey::ed25519::PublicKey::from_string(&r.address).map_err(|_| bad("bad address"))?;
    let message = format!("Sign in to BoothVault\nNonce: {}\nIssued: {}", Uuid::new_v4(), now());
    sqlx::query(
        "INSERT INTO challenges(address,message,expires) VALUES($1,$2,$3)
         ON CONFLICT (address) DO UPDATE SET message=$2, expires=$3",
    )
    .bind(&r.address)
    .bind(&message)
    .bind(now() + 300)
    .execute(&db)
    .await
    .map_err(ise)?;
    Ok(Json(ChallengeRes { message }))
}

#[derive(Deserialize)]
struct VerifyReq {
    address: String,
    signature: String,
}
#[derive(Serialize)]
struct VerifyRes {
    token: String,
    address: String,
}

async fn verify(State(db): State<PgPool>, Json(r): Json<VerifyReq>) -> Res<VerifyRes> {
    let message: String =
        sqlx::query_scalar("SELECT message FROM challenges WHERE address=$1 AND expires>$2")
            .bind(&r.address)
            .bind(now())
            .fetch_optional(&db)
            .await
            .map_err(ise)?
            .ok_or_else(|| bad("no active challenge"))?;
    verify_sig(&r.address, &message, &r.signature).map_err(|m| (StatusCode::UNAUTHORIZED, m))?;
    sqlx::query("DELETE FROM challenges WHERE address=$1")
        .bind(&r.address)
        .execute(&db)
        .await
        .map_err(ise)?;
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    sqlx::query("INSERT INTO sessions(token,address,expires) VALUES($1,$2,$3)")
        .bind(&token)
        .bind(&r.address)
        .bind(now() + 7 * 24 * 3600)
        .execute(&db)
        .await
        .map_err(ise)?;
    sqlx::query("INSERT INTO users(address) VALUES($1) ON CONFLICT DO NOTHING")
        .bind(&r.address)
        .execute(&db)
        .await
        .map_err(ise)?;
    Ok(Json(VerifyRes { token, address: r.address }))
}

// ---------- profile ----------
#[derive(Serialize, Deserialize, FromRow)]
struct User {
    address: String,
    display_name: String,
    is_vendor: bool,
    is_organiser: bool,
}

async fn get_me(State(db): State<PgPool>, h: HeaderMap) -> Res<User> {
    let addr = auth(&h, &db).await?;
    let u = sqlx::query_as::<_, User>("SELECT * FROM users WHERE address=$1")
        .bind(addr)
        .fetch_one(&db)
        .await
        .map_err(ise)?;
    Ok(Json(u))
}

#[derive(Deserialize)]
struct UpdateMe {
    display_name: String,
    is_vendor: bool,
    is_organiser: bool,
}

async fn put_me(State(db): State<PgPool>, h: HeaderMap, Json(r): Json<UpdateMe>) -> Res<User> {
    let addr = auth(&h, &db).await?;
    if !r.is_vendor && !r.is_organiser {
        return Err(bad("pick at least one role"));
    }
    if r.display_name.chars().count() > 60 {
        return Err(bad("name is too long"));
    }
    let u = sqlx::query_as::<_, User>(
        "UPDATE users SET display_name=$2, is_vendor=$3, is_organiser=$4
         WHERE address=$1 RETURNING *",
    )
    .bind(addr)
    .bind(r.display_name)
    .bind(r.is_vendor)
    .bind(r.is_organiser)
    .fetch_one(&db)
    .await
    .map_err(ise)?;
    Ok(Json(u))
}

// ---------- events (metadata only; money lives on-chain) ----------
#[derive(Serialize, Deserialize, FromRow)]
struct EventRow {
    on_chain_id: i32,
    organiser: String,
    title: String,
    description: String,
    location: String,
    category: String,
    image_url: String,
    event_time: i64,
}

#[derive(Deserialize)]
struct NewEvent {
    on_chain_id: i32,
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    location: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    image_url: String,
    event_time: i64,
}

async fn upsert_event(State(db): State<PgPool>, h: HeaderMap, Json(r): Json<NewEvent>) -> Res<EventRow> {
    let addr = auth(&h, &db).await?;
    if r.title.trim().is_empty() {
        return Err(bad("title required"));
    }
    if r.title.chars().count() > 120
        || r.description.chars().count() > 4000
        || r.location.chars().count() > 200
        || r.category.chars().count() > 60
        || r.image_url.chars().count() > 500
    {
        return Err(bad("a field is too long"));
    }
    // One row per (on-chain id, organiser): a stranger registering an id cannot block the real organiser.
    // The app only trusts the row whose organiser matches the event on the blockchain.
    let row = sqlx::query_as::<_, EventRow>(
        "INSERT INTO events(on_chain_id,organiser,title,description,location,category,image_url,event_time)
         VALUES($1,$2,$3,$4,$5,$6,$7,$8)
         ON CONFLICT (on_chain_id, organiser) DO UPDATE SET
           title=EXCLUDED.title, description=EXCLUDED.description, location=EXCLUDED.location,
           category=EXCLUDED.category, image_url=EXCLUDED.image_url, event_time=EXCLUDED.event_time
         RETURNING *",
    )
    .bind(r.on_chain_id)
    .bind(addr)
    .bind(r.title)
    .bind(r.description)
    .bind(r.location)
    .bind(r.category)
    .bind(r.image_url)
    .bind(r.event_time)
    .fetch_one(&db)
    .await
    .map_err(ise)?;
    Ok(Json(row))
}

async fn list_events(State(db): State<PgPool>) -> Res<Vec<EventRow>> {
    let rows = sqlx::query_as::<_, EventRow>("SELECT * FROM events ORDER BY event_time")
        .fetch_all(&db)
        .await
        .map_err(ise)?;
    Ok(Json(rows))
}

async fn get_event(State(db): State<PgPool>, Path(id): Path<i32>) -> Res<Vec<EventRow>> {
    let rows = sqlx::query_as::<_, EventRow>("SELECT * FROM events WHERE on_chain_id=$1")
        .bind(id)
        .fetch_all(&db)
        .await
        .map_err(ise)?;
    Ok(Json(rows))
}

// ---------- transaction history ----------
#[derive(Serialize, Deserialize, FromRow)]
struct TxRow {
    tx_hash: String,
    address: String,
    kind: String,
    event_id: Option<i32>,
    booking_id: Option<i32>,
    created: i64,
}

#[derive(Deserialize)]
struct NewTx {
    tx_hash: String,
    kind: String,
    event_id: Option<i32>,
    booking_id: Option<i32>,
}

async fn record_tx(State(db): State<PgPool>, h: HeaderMap, Json(r): Json<NewTx>) -> Res<TxRow> {
    let addr = auth(&h, &db).await?;
    let row = sqlx::query_as::<_, TxRow>(
        "INSERT INTO txs(tx_hash,address,kind,event_id,booking_id,created)
         VALUES($1,$2,$3,$4,$5,$6)
         ON CONFLICT (tx_hash, address) DO UPDATE SET kind=txs.kind
         RETURNING *",
    )
    .bind(r.tx_hash)
    .bind(addr)
    .bind(r.kind)
    .bind(r.event_id)
    .bind(r.booking_id)
    .bind(now())
    .fetch_one(&db)
    .await
    .map_err(ise)?;
    Ok(Json(row))
}

async fn my_txs(State(db): State<PgPool>, h: HeaderMap) -> Res<Vec<TxRow>> {
    let addr = auth(&h, &db).await?;
    let rows = sqlx::query_as::<_, TxRow>("SELECT * FROM txs WHERE address=$1 ORDER BY created DESC")
        .bind(addr)
        .fetch_all(&db)
        .await
        .map_err(ise)?;
    Ok(Json(rows))
}

async fn events_txs(State(db): State<PgPool>, Path(id): Path<i32>) -> Res<Vec<TxRow>> {
    let rows = sqlx::query_as::<_, TxRow>("SELECT * FROM txs WHERE event_id=$1 ORDER BY created DESC")
        .bind(id)
        .fetch_all(&db)
        .await
        .map_err(ise)?;
    Ok(Json(rows))
}

// ---------- disputes (explanations only; the money decision lives on-chain) ----------
#[derive(Serialize, Deserialize, FromRow)]
struct DisputeRow {
    booking_id: i32,
    event_id: i32,
    raised_by: String,
    reason: String,
    created: i64,
}

#[derive(Deserialize)]
struct NewDispute {
    booking_id: i32,
    event_id: i32,
    reason: String,
}

async fn save_dispute(State(db): State<PgPool>, h: HeaderMap, Json(r): Json<NewDispute>) -> Res<DisputeRow> {
    let addr = auth(&h, &db).await?;
    let reason = r.reason.trim().to_string();
    if reason.is_empty() || reason.chars().count() > 4000 {
        return Err(bad("reason must be 1 to 4000 characters"));
    }
    // Keyed by (booking, wallet): the app shows the row written by the booking's real owner.
    let row = sqlx::query_as::<_, DisputeRow>(
        "INSERT INTO disputes(booking_id,event_id,raised_by,reason,created)
         VALUES($1,$2,$3,$4,$5)
         ON CONFLICT (booking_id, raised_by) DO UPDATE SET reason=EXCLUDED.reason
         RETURNING *",
    )
    .bind(r.booking_id)
    .bind(r.event_id)
    .bind(addr)
    .bind(reason)
    .bind(now())
    .fetch_one(&db)
    .await
    .map_err(ise)?;
    Ok(Json(row))
}

async fn list_disputes(State(db): State<PgPool>, h: HeaderMap) -> Res<Vec<DisputeRow>> {
    let addr = auth(&h, &db).await?;
    // Admin sees every dispute; everyone else only those they raised or that concern their own events.
    let rows = if addr == admin_address() {
        sqlx::query_as::<_, DisputeRow>("SELECT * FROM disputes ORDER BY created DESC")
            .fetch_all(&db)
            .await
    } else {
        sqlx::query_as::<_, DisputeRow>(
            "SELECT d.* FROM disputes d
             WHERE d.raised_by=$1
                OR EXISTS (SELECT 1 FROM events e WHERE e.on_chain_id=d.event_id AND e.organiser=$1)
             ORDER BY d.created DESC",
        )
        .bind(&addr)
        .fetch_all(&db)
        .await
    }
    .map_err(ise)?;
    Ok(Json(rows))
}

async fn get_dispute(State(db): State<PgPool>, h: HeaderMap, Path(id): Path<i32>) -> Res<Vec<DisputeRow>> {
    let addr = auth(&h, &db).await?;
    if !is_party(&db, &addr, id).await? {
        return Err(forbidden());
    }
    let rows = sqlx::query_as::<_, DisputeRow>("SELECT * FROM disputes WHERE booking_id=$1")
        .bind(id)
        .fetch_all(&db)
        .await
        .map_err(ise)?;
    Ok(Json(rows))
}

/// A message in a dispute: a party's statement, the admin's ruling note, or the admin asking for more evidence.
#[derive(Serialize, FromRow)]
struct NoteRow {
    id: i32,
    booking_id: i32,
    author: String,
    kind: String,
    body: String,
    deadline: Option<i64>,
    created: i64,
}

#[derive(Deserialize)]
struct NewNote {
    kind: String,
    body: String,
    deadline: Option<i64>,
}

async fn add_note(
    State(db): State<PgPool>,
    h: HeaderMap,
    Path(id): Path<i32>,
    Json(r): Json<NewNote>,
) -> Res<NoteRow> {
    let addr = auth(&h, &db).await?;
    let body = r.body.trim().to_string();
    if body.is_empty() || body.chars().count() > 2000 {
        return Err(bad("message must be 1 to 2000 characters"));
    }
    match r.kind.as_str() {
        "statement" => {}
        "admin_note" | "evidence_request" => {
            if addr != admin_address() {
                return Err((StatusCode::FORBIDDEN, "admin only".to_string()));
            }
        }
        _ => return Err(bad("unknown message type")),
    }
    let deadline = if r.kind == "evidence_request" {
        let d = r.deadline.ok_or_else(|| bad("deadline required"))?;
        if d <= now() || d > now() + 7 * 24 * 3600 {
            return Err(bad("deadline must be within the next 7 days"));
        }
        Some(d)
    } else {
        None
    };
    let count: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM dispute_notes WHERE booking_id=$1 AND author=$2")
        .bind(id)
        .bind(&addr)
        .fetch_one(&db)
        .await
        .map_err(ise)?;
    if count >= 12 {
        return Err(bad("too many messages"));
    }
    let row = sqlx::query_as::<_, NoteRow>(
        "INSERT INTO dispute_notes(booking_id,author,kind,body,deadline,created)
         VALUES($1,$2,$3,$4,$5,$6)
         RETURNING id,booking_id,author,kind,body,deadline,created",
    )
    .bind(id)
    .bind(&addr)
    .bind(r.kind)
    .bind(body)
    .bind(deadline)
    .bind(now())
    .fetch_one(&db)
    .await
    .map_err(ise)?;
    Ok(Json(row))
}

async fn list_notes(State(db): State<PgPool>, h: HeaderMap, Path(id): Path<i32>) -> Res<Vec<NoteRow>> {
    let addr = auth(&h, &db).await?;
    if !is_party(&db, &addr, id).await? {
        return Err(forbidden());
    }
    let rows = sqlx::query_as::<_, NoteRow>(
        "SELECT id,booking_id,author,kind,body,deadline,created FROM dispute_notes WHERE booking_id=$1 ORDER BY id",
    )
    .bind(id)
    .fetch_all(&db)
    .await
    .map_err(ise)?;
    Ok(Json(rows))
}

// ---------- dispute evidence (photos, short videos, PDFs) ----------
#[derive(Serialize, FromRow)]
struct EvidenceMeta {
    id: i32,
    booking_id: i32,
    uploader: String,
    filename: String,
    mime: String,
    size: i32,
    sha256: String,
    created: i64,
}

const MAX_FILES_PER_UPLOADER: i64 = 8;
const MAX_UPLOAD_BYTES: usize = 25 * 1024 * 1024;
const ALLOWED_TYPES: [&str; 8] = [
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/gif",
    "video/mp4",
    "video/webm",
    "video/quicktime",
    "application/pdf",
];

fn admin_address() -> String {
    std::env::var("ADMIN_ADDRESS")
        .unwrap_or_else(|_| "GCX72CQE22QXUTBX2EATA4HOPYVG4D3M7BA4PD3C7Z3PZTBSX72U2B63".to_string())
}

/// The raw file is the request body. The vendor, the event's organiser and the admin may add evidence.
async fn add_evidence(
    State(db): State<PgPool>,
    h: HeaderMap,
    Path(id): Path<i32>,
    body: Bytes,
) -> Res<EvidenceMeta> {
    let addr = auth(&h, &db).await?;
    let rows = sqlx::query_as::<_, (String, i32)>("SELECT raised_by, event_id FROM disputes WHERE booking_id=$1")
        .bind(id)
        .fetch_all(&db)
        .await
        .map_err(ise)?;
    if rows.is_empty() {
        return Err((StatusCode::NOT_FOUND, "dispute not found".to_string()));
    }
    let mut allowed = addr == admin_address() || rows.iter().any(|r| r.0 == addr);
    if !allowed {
        for (_, event_id) in &rows {
            let organisers = sqlx::query_scalar::<_, String>("SELECT organiser FROM events WHERE on_chain_id=$1")
                .bind(*event_id)
                .fetch_all(&db)
                .await
                .map_err(ise)?;
            if organisers.iter().any(|o| *o == addr) {
                allowed = true;
                break;
            }
        }
    }
    if !allowed {
        return Err((StatusCode::FORBIDDEN, "not a party to this dispute".to_string()));
    }
    if body.is_empty() {
        return Err(bad("empty file"));
    }
    let mime = h
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    if !ALLOWED_TYPES.contains(&mime.as_str()) {
        return Err(bad("unsupported file type"));
    }
    let count: i64 = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM evidence WHERE booking_id=$1 AND uploader=$2")
        .bind(id)
        .bind(&addr)
        .fetch_one(&db)
        .await
        .map_err(ise)?;
    if count >= MAX_FILES_PER_UPLOADER {
        return Err(bad("too many files"));
    }
    let filename: String = h
        .get("x-filename")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("file")
        .chars()
        .take(120)
        .collect();
    let mut hasher = Sha256::new();
    hasher.update(&body);
    let digest = hasher.finalize();
    let sha: String = digest[..].iter().map(|b| format!("{:02x}", b)).collect();
    let row = sqlx::query_as::<_, EvidenceMeta>(
        "INSERT INTO evidence(booking_id,uploader,filename,mime,size,sha256,data,created)
         VALUES($1,$2,$3,$4,$5,$6,$7,$8)
         RETURNING id,booking_id,uploader,filename,mime,size,sha256,created",
    )
    .bind(id)
    .bind(&addr)
    .bind(filename)
    .bind(mime)
    .bind(body.len() as i32)
    .bind(sha)
    .bind(body.to_vec())
    .bind(now())
    .fetch_one(&db)
    .await
    .map_err(ise)?;
    Ok(Json(row))
}

/// Ends the session so the token stops working immediately.
async fn logout(State(db): State<PgPool>, h: HeaderMap) -> Result<StatusCode, Err> {
    if let Some(token) = h
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
    {
        sqlx::query("DELETE FROM sessions WHERE token=$1")
            .bind(token)
            .execute(&db)
            .await
            .map_err(ise)?;
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn list_evidence(State(db): State<PgPool>, h: HeaderMap, Path(id): Path<i32>) -> Res<Vec<EvidenceMeta>> {
    let addr = auth(&h, &db).await?;
    if !is_party(&db, &addr, id).await? {
        return Err(forbidden());
    }
    let rows = sqlx::query_as::<_, EvidenceMeta>(
        "SELECT id,booking_id,uploader,filename,mime,size,sha256,created FROM evidence WHERE booking_id=$1 ORDER BY id",
    )
    .bind(id)
    .fetch_all(&db)
    .await
    .map_err(ise)?;
    Ok(Json(rows))
}

async fn evidence_file(State(db): State<PgPool>, h: HeaderMap, Path(id): Path<i32>) -> Result<impl IntoResponse, Err> {
    let addr = auth(&h, &db).await?;
    let booking_id = sqlx::query_scalar::<_, i32>("SELECT booking_id FROM evidence WHERE id=$1")
        .bind(id)
        .fetch_optional(&db)
        .await
        .map_err(ise)?
        .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
    if !is_party(&db, &addr, booking_id).await? {
        return Err(forbidden());
    }
    let (mime, data) = sqlx::query_as::<_, (String, Vec<u8>)>("SELECT mime, data FROM evidence WHERE id=$1")
        .bind(id)
        .fetch_optional(&db)
        .await
        .map_err(ise)?
        .ok_or((StatusCode::NOT_FOUND, "not found".to_string()))?;
    Ok((
        [
            (header::CONTENT_TYPE, mime),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
        ],
        data,
    ))
}

/// Is this wallet involved in the dispute on `booking_id`? That means the admin, the vendor who
/// raised it, or the organiser of its event. Note: the backend does not read the blockchain, so
/// this is only as strong as the saved records. It stops casual scraping, not a determined faker.
async fn is_party(db: &PgPool, addr: &str, booking_id: i32) -> Result<bool, Err> {
    if addr == admin_address() {
        return Ok(true);
    }
    let rows = sqlx::query_as::<_, (String, i32)>("SELECT raised_by, event_id FROM disputes WHERE booking_id=$1")
        .bind(booking_id)
        .fetch_all(db)
        .await
        .map_err(ise)?;
    if rows.iter().any(|r| r.0 == addr) {
        return Ok(true);
    }
    for (_, event_id) in &rows {
        let organisers = sqlx::query_scalar::<_, String>("SELECT organiser FROM events WHERE on_chain_id=$1")
            .bind(*event_id)
            .fetch_all(db)
            .await
            .map_err(ise)?;
        if organisers.iter().any(|o| o == addr) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn forbidden() -> Err {
    (StatusCode::FORBIDDEN, "not a party to this dispute".to_string())
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("cannot connect to Postgres");
    sqlx::raw_sql(include_str!("../schema.sql"))
        .execute(&pool)
        .await
        .expect("schema failed");
    // Remove expired sign-in challenges and sessions now, then once an hour.
    let cleaner = pool.clone();
    tokio::spawn(async move {
        loop {
            let _ = sqlx::query("DELETE FROM challenges WHERE expires < $1")
                .bind(now())
                .execute(&cleaner)
                .await;
            let _ = sqlx::query("DELETE FROM sessions WHERE expires < $1")
                .bind(now())
                .execute(&cleaner)
                .await;
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
        }
    });

    let app = Router::new()
        .route("/health", get(health))
        .route("/auth/challenge", post(challenge))
        .route("/auth/verify", post(verify))
        .route("/auth/logout", post(logout))
        .route("/me", get(get_me).put(put_me))
        .route("/me/tx", get(my_txs))
        .route("/events", get(list_events).post(upsert_event))
        .route("/events/{id}", get(get_event))
        .route("/events/{id}/tx", get(events_txs))
        .route("/tx", post(record_tx))
        .route("/disputes", get(list_disputes).post(save_dispute))
        .route("/disputes/{id}", get(get_dispute))
        .route("/disputes/{id}/notes", get(list_notes).post(add_note))
        .route("/disputes/{id}/evidence", get(list_evidence).post(add_evidence))
        .route("/evidence/{id}/file", get(evidence_file))
        .layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("backend listening on :3000");
    axum::serve(listener, app).await.unwrap();
}
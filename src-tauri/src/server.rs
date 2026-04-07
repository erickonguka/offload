use axum::extract::ws as ax_extract_ws;
use axum::{
    extract::{ws::{Message, WebSocket, WebSocketUpgrade}, State},
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post, delete},
    Router,
};
use base64::{engine::general_purpose, Engine};
use chrono::Utc;
use image::Luma;
use local_ip_address::{local_ip, list_afinet_netifas};
use mdns_sd::{ServiceDaemon, ServiceInfo};
use qrcode::QrCode;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{net::SocketAddr, path::PathBuf, sync::{Arc, Mutex}};
use tokio::sync::broadcast;
use tower_http::services::{ServeDir, ServeFile};
use uuid::Uuid;

// -- State -------------------------------------------------------------------

pub struct AppState {
    pub db:                Mutex<Connection>,
    pub tx:                broadcast::Sender<String>,
    pub cloud_url:         Mutex<Option<String>>,
    pub cloud_token:       Mutex<Option<String>>,
    pub services:          Mutex<Vec<String>>,
    pub terminals:         Mutex<Vec<String>>,
    pub fields:            Mutex<Value>,
    pub queue_config:      Mutex<Value>,
    pub admin_password:    Mutex<Option<String>>,
    pub terminal_sessions: Mutex<std::collections::HashMap<String, String>>,
    pub service_terminals: Mutex<std::collections::HashMap<String, Vec<String>>>, // service -> terminals
}

// -- Types -------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ticket {
    pub id:            String,
    pub number:        i64,
    pub service:       String,
    pub name:          String,
    pub phone:         Option<String>,
    pub status:        String,
    pub fields:        Value,
    pub device_id:     Option<String>,
    pub terminal_name: Option<String>,
    pub created_at:    String,
    pub synced:        bool,
    pub rating:        Option<i64>,
    pub priority:      bool,
}

#[derive(Debug, Deserialize)]
pub struct JoinRequest {
    pub service:   String,
    pub name:      String,
    pub phone:     Option<String>,
    pub device_id: String,
    pub fields:    Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallNextRequest {
    pub terminal_name: String,
}

#[derive(Debug, Deserialize)]
pub struct SaveQueueRequest {
    pub name:      String,
    pub services:  Vec<String>,
    pub fields:    Value,
    pub terminals: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavedQueue {
    pub id:         String,
    pub name:       String,
    pub services:   Vec<String>,
    pub terminals:  Vec<String>,
    pub fields:     Value,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueEvent {
    pub event:  String,
    pub ticket: Option<Ticket>,
    pub queue:  Vec<Ticket>,
    pub all:    Vec<Ticket>,
    pub served: i64,
}

#[derive(Debug, Deserialize)]
pub struct AdminAuthRequest {
    pub password:      String,
    pub terminal_name: Option<String>,
    pub device_id:     Option<String>,
}

// -- Tauri Commands -----------------------------------------------------------

#[tauri::command]
pub async fn start_server(
    state:        tauri::State<'_, Arc<AppState>>,
    queue_name:   String,
    services:     Vec<String>,
    fields:       Value,
    terminals:    Vec<String>,
    queue_config: Value,
    cloud_url:    String,
    token:        String,
    password:     String,
) -> Result<String, String> {
    let _ = clear_queue_logic(&state.db.lock().unwrap(), &state.tx);

    *state.services.lock().unwrap()          = services.clone();
    *state.terminals.lock().unwrap()         = terminals.clone();
    *state.fields.lock().unwrap()            = fields;
    *state.queue_config.lock().unwrap()      = queue_config;
    *state.service_terminals.lock().unwrap() = std::collections::HashMap::new();
    if !cloud_url.is_empty() {
        *state.cloud_url.lock().unwrap()   = Some(cloud_url);
        *state.cloud_token.lock().unwrap() = Some(token);
    }
    if !password.is_empty() {
        *state.admin_password.lock().unwrap() = Some(password);
    }

    let ip        = best_local_ip();
    let bind_addr = SocketAddr::from(([0, 0, 0, 0], 3030u16));
    let sc        = Arc::clone(&state);

    tokio::spawn(async move {
        match tokio::net::TcpListener::bind(bind_addr).await {
            Ok(listener) => { axum::serve(listener, build_router(sc)).await.unwrap_or(()); }
            Err(e) => { eprintln!("[offload] Failed to bind port 3030: {}", e); }
        }
    });

    // Give the server a moment to start
    tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

    if let Ok(mdns) = ServiceDaemon::new() {
        if let Ok(svc) = ServiceInfo::new("_http._tcp.local.", "offload", "queue.local.", ip, 3030, None) {     
            let _ = mdns.register(svc);
        }
    }

    let url = format!("http://{}:3030", ip);
    let qr  = QrCode::new(url.as_bytes()).map_err(|e| e.to_string())?;
    let img = qr.render::<Luma<u8>>().build();
    let mut buf = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let qr_b64 = general_purpose::STANDARD.encode(&buf);

    Ok(serde_json::json!({
        "ip": ip.to_string(), "url": url, "qr": qr_b64,
        "queue_name": queue_name, "services": services, "terminals": terminals,
    }).to_string())
}

#[tauri::command]
pub async fn call_next(
    state:         tauri::State<'_, Arc<AppState>>,
    terminal_name: String,
) -> Result<String, String> {
    let st = state.service_terminals.lock().unwrap().clone();
    call_next_logic(&state.db.lock().unwrap(), &state.tx, terminal_name, &st)
}

fn call_next_logic(db: &Connection, tx: &broadcast::Sender<String>, terminal: String, service_terminals: &std::collections::HashMap<String, Vec<String>>) -> Result<String, String> {
    // Find services assigned to this terminal
    let assigned: Vec<&String> = service_terminals.iter()
        .filter(|(_, terminals)| terminals.contains(&terminal))
        .map(|(svc, _)| svc)
        .collect();

    let ticket = if !assigned.is_empty() {
        // Only serve tickets whose service is assigned to this terminal — no cross-service fallback
        let placeholders = assigned.iter().enumerate()
            .map(|(i, _)| format!("?{}", i + 2))
            .collect::<Vec<_>>().join(",");
        let sql = format!(
            "SELECT id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced,rating,priority
             FROM tickets WHERE status='waiting' AND service IN ({}) ORDER BY number ASC LIMIT 1",
            placeholders
        );
        let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
        let params: Vec<&dyn rusqlite::ToSql> = assigned.iter().map(|s| s as &dyn rusqlite::ToSql).collect();
        stmt.query_row(params.as_slice(), row_to_ticket).ok()
    } else {
        // No service mapping set — serve any waiting ticket (including those with no pre-assigned terminal
        // or those pre-assigned to this terminal)
        db.query_row(
            "SELECT id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced,rating,priority
             FROM tickets WHERE status='waiting'
             AND (terminal_name IS NULL OR terminal_name = ?1)
             ORDER BY number ASC LIMIT 1",
            params![terminal],
            row_to_ticket,
        ).ok()
        .or_else(|| {
            // Fallback: any waiting ticket not yet claimed by another terminal
            db.query_row(
                "SELECT id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced,rating,priority
                 FROM tickets WHERE status='waiting' AND terminal_name IS NULL
                 ORDER BY number ASC LIMIT 1",
                [], row_to_ticket,
            ).ok()
        })
    };

    if let Some(mut t) = ticket {
        db.execute("UPDATE tickets SET status='called', terminal_name=?1 WHERE id=?2", params![terminal, t.id])
            .map_err(|e| e.to_string())?;
        t.status = "called".into();
        t.terminal_name = Some(terminal);
        let (queue, all, served) = fetch_all(db);
        let _ = tx.send(serde_json::to_string(&QueueEvent {
            event: "called".into(), ticket: Some(t.clone()), queue, all, served,
        }).unwrap());
        Ok(serde_json::to_string(&t).unwrap())
    } else {
        Err("No waiting tickets".into())
    }
}

#[tauri::command]
pub async fn clear_queue(state: tauri::State<'_, Arc<AppState>>) -> Result<(), String> {
    clear_queue_logic(&state.db.lock().unwrap(), &state.tx)
}

#[tauri::command]
pub async fn stop_server(state: tauri::State<'_, Arc<AppState>>) -> Result<(), String> {
    let _ = state.tx.send(serde_json::json!({ "event": "server_stopped" }).to_string());
    Ok(())
}

fn clear_queue_logic(db: &Connection, tx: &broadcast::Sender<String>) -> Result<(), String> {
    db.execute("DELETE FROM tickets", [])
        .map_err(|e| e.to_string())?;
    let _ = tx.send(serde_json::to_string(&QueueEvent {
        event: "cleared".into(), ticket: None, queue: vec![], all: vec![], served: 0,
    }).unwrap());
    Ok(())
}

#[tauri::command]
pub async fn save_queue(
    state: tauri::State<'_, Arc<AppState>>,
    req:   SaveQueueRequest,
) -> Result<String, String> {
    save_queue_logic(&state.db.lock().unwrap(), req)
}

fn save_queue_logic(db: &Connection, req: SaveQueueRequest) -> Result<String, String> {
    let id  = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let services_json  = serde_json::to_string(&req.services).unwrap();
    let terminals_json = serde_json::to_string(&req.terminals.unwrap_or_default()).unwrap();
    let fields_json    = serde_json::to_string(&req.fields).unwrap();
    db.execute(
        "INSERT INTO queues (id,name,services,terminals,fields,created_at) VALUES (?1,?2,?3,?4,?5,?6)",
        params![id, req.name, services_json, terminals_json, fields_json, now],
    ).map_err(|e| e.to_string())?;
    Ok(id)
}

#[tauri::command]
pub async fn load_queues(state: tauri::State<'_, Arc<AppState>>) -> Result<String, String> {
    load_queues_logic(&state.db.lock().unwrap())
}

fn load_queues_logic(db: &Connection) -> Result<String, String> {
    let mut stmt = db.prepare(
        "SELECT id,name,services,terminals,fields,created_at FROM queues ORDER BY created_at DESC"
    ).unwrap();
    let queues: Vec<SavedQueue> = stmt.query_map([], |row| {
        let services:  Vec<String> = serde_json::from_str(&row.get::<_,String>(2)?).unwrap_or_default();
        let terminals: Vec<String> = serde_json::from_str(&row.get::<_,String>(3).unwrap_or_default()).unwrap_or_default();
        let fields: Value          = serde_json::from_str(&row.get::<_,String>(4)?).unwrap_or(Value::Null);
        Ok(SavedQueue {
            id:         row.get(0)?,
            name:       row.get(1)?,
            services,
            terminals,
            fields,
            created_at: row.get(5)?,
        })
    }).unwrap().filter_map(|r| r.ok()).collect();
    Ok(serde_json::to_string(&queues).unwrap())
}

#[tauri::command]
pub async fn delete_queue(
    state: tauri::State<'_, Arc<AppState>>,
    id:    String,
) -> Result<(), String> {
    delete_queue_logic(&state.db.lock().unwrap(), id)
}

fn delete_queue_logic(db: &Connection, id: String) -> Result<(), String> {
    db.execute("DELETE FROM queues WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn sync_to_cloud(
    state:     tauri::State<'_, Arc<AppState>>,
    cloud_url: String,
    token:     String,
) -> Result<String, String> {
    sync_to_cloud_logic(state, cloud_url, token).await
}

async fn sync_to_cloud_logic(
    state:     tauri::State<'_, Arc<AppState>>,
    cloud_url: String,
    token:     String,
) -> Result<String, String> {
    let url = if cloud_url.is_empty() { state.cloud_url.lock().unwrap().clone().ok_or("No URL")? } else { cloud_url };
    let tok  = if token.is_empty()    { state.cloud_token.lock().unwrap().clone().ok_or("No token")? } else { token };
    let unsynced: Vec<Ticket> = {
        let db = state.db.lock().unwrap();
        let mut s = db.prepare(
            "SELECT id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced,rating,priority FROM tickets WHERE synced=0 ORDER BY number ASC"
        ).unwrap();
        s.query_map([], row_to_ticket).unwrap().filter_map(|r| r.ok()).collect()
    };
    if unsynced.is_empty() { return Ok("Nothing to sync".into()); }
    let res = reqwest::Client::new()
        .post(format!("{}/api/offload/sync", url))
        .bearer_auth(&tok).json(&unsynced).send().await.map_err(|e| e.to_string())?;
    if res.status().is_success() {
        let db = state.db.lock().unwrap();
        for t in &unsynced { db.execute("UPDATE tickets SET synced=1 WHERE id=?1", params![t.id]).ok(); }       
        Ok(format!("Synced {} tickets", unsynced.len()))
    } else {
        Err(format!("Sync failed: {}", res.status()))
    }
}

// -- HTTP Router --------------------------------------------------------------

pub fn build_router(state: Arc<AppState>) -> Router {
    // Asset paths — only used on desktop; Android serves assets via Tauri's asset protocol
    let pwa_dir = {
        let dev  = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pwa/dist");
        let bin  = std::env::current_exe().ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("pwa");
        if dev.exists() { dev } else { bin }
    };
    let pwa_index   = pwa_dir.join("index.html");
    let admin_dir = {
        let dev  = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist");
        let bin  = std::env::current_exe().ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("admin");
        if dev.exists() { dev } else { bin }
    };
    let admin_index = admin_dir.join("index.html");

    Router::new()
        .route("/api/join",     post(join_queue))
        .route("/api/resume/:device_id", get(resume_session))
        .route("/api/queue",    get(api_queue))
        .route("/api/services",  get(api_services))
        .route("/api/terminals", get(api_terminals))
        .route("/api/fields",    get(api_fields))
        .route("/api/config",    get(api_config))
        .route("/ws",           get(ws_handler))
        .route("/api/admin/login",      post(api_admin_login))
        .route("/api/admin/logout",     post(api_admin_logout))
        .route("/api/admin/resume",     post(api_admin_resume))
        .route("/api/admin/state",       get(api_admin_state))
        .route("/api/admin/call-next",  post(api_admin_call_next))
        .route("/api/admin/clear-queue", post(api_admin_clear_queue))
        .route("/api/admin/queues",     get(api_admin_load_queues))
        .route("/api/admin/save-queue", post(api_admin_save_queue))
        .route("/api/admin/queue/:id",  delete(api_admin_delete_queue))
        .route("/api/admin/update-settings", post(api_admin_update_settings))
        .route("/api/admin/reorder", post(api_admin_reorder))
        .route("/api/service-terminals", get(api_service_terminals))
        .route("/api/service-terminals", post(api_set_service_terminals))
        .route("/api/rate/:ticket_id", post(api_rate_ticket))
        .with_state(state)
        .nest_service("/admin", ServeDir::new(&admin_dir).not_found_service(ServeFile::new(admin_index)))       
        .nest_service("/", ServeDir::new(&pwa_dir).not_found_service(ServeFile::new(pwa_index)))
}

async fn resume_session(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(device_id): axum::extract::Path<String>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    // Include 'called' tickets so user sees their called status after refresh
    let ticket = db.query_row(
        "SELECT id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced,rating,priority
         FROM tickets WHERE device_id=?1 AND status IN ('waiting','called') ORDER BY number DESC LIMIT 1",
        params![device_id], row_to_ticket,
    ).ok();

    match ticket {
        Some(t) => (StatusCode::OK, Json(t)).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn api_admin_login(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<AdminAuthRequest>,
) -> impl IntoResponse {
    // Verify password first
    {
        let pass = state.admin_password.lock().unwrap();
        if pass.is_some() && pass.as_ref().unwrap() != req.password.as_str() {
            return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({ "error": "Invalid PIN" }))).into_response()
        }
    }

    let terminal = match &req.terminal_name {
        Some(t) if !t.is_empty() => t.clone(),
        _ => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({ "error": "terminal_name required" }))).into_response(),
    };
    let device_id = req.device_id.clone().unwrap_or_default();

    let mut sessions = state.terminal_sessions.lock().unwrap();

    // Check if this terminal is already claimed by a different device
    let existing_device = sessions.iter()
        .find(|(_, t)| *t == &terminal)
        .map(|(d, _)| d.clone());

    if let Some(owner) = existing_device {
        if owner != device_id {
            return (StatusCode::CONFLICT, Json(serde_json::json!({
                "error": format!("Terminal '{}' is already in use by another device", terminal)
            }))).into_response()
        }
    }

    // Register or refresh this device -> terminal mapping
    if !device_id.is_empty() {
        sessions.insert(device_id, terminal.clone());
    }

    (StatusCode::OK, Json(serde_json::json!({ "token": "local-admin-session", "terminal": terminal }))).into_response()
}

async fn api_admin_logout(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<AdminAuthRequest>,
) -> impl IntoResponse {
    if let Some(device_id) = &req.device_id {
        state.terminal_sessions.lock().unwrap().remove(device_id);
    }
    StatusCode::OK
}

// POST { device_id } -> 200 { terminal } if still valid, 404 if not
async fn api_admin_resume(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<AdminAuthRequest>,
) -> impl IntoResponse {
    let device_id = req.device_id.clone().unwrap_or_default();
    let sessions  = state.terminal_sessions.lock().unwrap();
    match sessions.get(&device_id) {
        Some(terminal) => (StatusCode::OK, Json(serde_json::json!({ "terminal": terminal }))).into_response(),
        None           => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn api_admin_state(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    let (queue, all, served) = fetch_all(&db);
    let last_called = all.iter().filter(|t| t.status == "called").last().cloned();
    Json(serde_json::json!({
        "queue":         queue,
        "all":           all,
        "served":        served,
        "current":       last_called,
        "queue_name":    "",
        "services":      *state.services.lock().unwrap(),
        "terminals":     *state.terminals.lock().unwrap(),
        "service_terminals": *state.service_terminals.lock().unwrap(),
    }))
}

async fn api_admin_call_next(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<CallNextRequest>,
) -> impl IntoResponse {
    let st = state.service_terminals.lock().unwrap().clone();
    match call_next_logic(&state.db.lock().unwrap(), &state.tx, req.terminal_name, &st) {
        Ok(t) => (StatusCode::OK, t).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, e).into_response(),
    }
}

async fn api_admin_clear_queue(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match clear_queue_logic(&state.db.lock().unwrap(), &state.tx) {
        Ok(_) => StatusCode::OK.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

#[derive(Debug, Deserialize)]
struct RateRequest { rating: i64 }

#[derive(Debug, Deserialize)]
struct ReorderRequest {
    ticket_id: String,
    position:  i64, // 1 = front of queue
}

async fn api_admin_reorder(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<ReorderRequest>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    // Get all waiting tickets ordered by number
    let mut stmt = db.prepare(
        "SELECT id, number FROM tickets WHERE status='waiting' ORDER BY number ASC"
    ).unwrap();
    let rows: Vec<(String, i64)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
        .filter_map(|r| r.ok()).collect();

    let pos = (req.position.max(1) as usize).min(rows.len());
    // Find the target ticket's current number
    let target = rows.iter().find(|(id, _)| *id == req.ticket_id);
    if target.is_none() { return StatusCode::NOT_FOUND.into_response(); }
    let _target_num = target.unwrap().1;

    // Renumber: insert target at pos, shift others
    let mut ordered: Vec<String> = rows.iter().map(|(id, _)| id.clone())
        .filter(|id| *id != req.ticket_id).collect();
    ordered.insert(pos - 1, req.ticket_id.clone());

    // Assign new numbers starting from the minimum existing number
    let base = rows.iter().map(|(_, n)| *n).min().unwrap_or(1);
    for (i, id) in ordered.iter().enumerate() {
        let new_num = base + i as i64;
        db.execute("UPDATE tickets SET number=?1 WHERE id=?2", params![new_num, id]).ok();
    }
    // Mark reordered ticket as priority
    db.execute("UPDATE tickets SET priority=1 WHERE id=?1", params![req.ticket_id]).ok();

    let (queue, all, served) = fetch_all(&db);
    let _ = state.tx.send(serde_json::to_string(&QueueEvent {
        event: "reordered".into(), ticket: None, queue, all, served,
    }).unwrap());
    StatusCode::OK.into_response()
}

async fn api_rate_ticket(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(ticket_id): axum::extract::Path<String>,
    Json(req): Json<RateRequest>,
) -> impl IntoResponse {
    let rating = req.rating.clamp(1, 5);
    let db = state.db.lock().unwrap();
    match db.execute("UPDATE tickets SET rating=?1 WHERE id=?2 AND status='called'", params![rating, ticket_id]) {
        Ok(n) if n > 0 => {
            let (queue, all, served) = fetch_all(&db);
            let _ = state.tx.send(serde_json::to_string(&serde_json::json!({
                "event": "rated", "ticket_id": ticket_id, "rating": rating, "queue": queue, "all": all, "served": served
            })).unwrap());
            StatusCode::OK.into_response()
        }
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn api_service_terminals(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(state.service_terminals.lock().unwrap().clone())
}

#[derive(Debug, Deserialize)]
struct UpdateSettingsRequest {
    terminals:       Option<Vec<String>>,
    services:        Option<Vec<String>>,
    service_terminals: Option<std::collections::HashMap<String, Vec<String>>>,
}

async fn api_set_service_terminals(
    State(state): State<Arc<AppState>>,
    Json(body):   Json<std::collections::HashMap<String, Vec<String>>>,
) -> impl IntoResponse {
    *state.service_terminals.lock().unwrap() = body;
    StatusCode::OK
}

async fn api_admin_update_settings(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<UpdateSettingsRequest>,
) -> impl IntoResponse {
    if let Some(t) = req.terminals        { *state.terminals.lock().unwrap()         = t; }
    if let Some(s) = req.services         { *state.services.lock().unwrap()          = s; }
    if let Some(st) = req.service_terminals { *state.service_terminals.lock().unwrap() = st; }
    StatusCode::OK
}

async fn api_admin_load_queues(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    match load_queues_logic(&state.db.lock().unwrap()) {
        Ok(q) => (StatusCode::OK, q).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn api_admin_save_queue(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<SaveQueueRequest>,
) -> impl IntoResponse {
    match save_queue_logic(&state.db.lock().unwrap(), req) {
        Ok(id) => (StatusCode::CREATED, id).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn api_admin_delete_queue(
    State(state): State<Arc<AppState>>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> impl IntoResponse {
    match delete_queue_logic(&state.db.lock().unwrap(), id) {
        Ok(_) => StatusCode::OK.into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

async fn api_services(State(state): State<Arc<AppState>>) -> Json<Vec<String>> {
    Json(state.services.lock().unwrap().clone())
}

async fn api_terminals(State(state): State<Arc<AppState>>) -> Json<Vec<String>> {
    Json(state.terminals.lock().unwrap().clone())
}

async fn api_fields(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(state.fields.lock().unwrap().clone())
}

async fn api_config(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(state.queue_config.lock().unwrap().clone())
}

async fn join_queue(
    State(state): State<Arc<AppState>>,
    Json(req):    Json<JoinRequest>,
) -> impl IntoResponse {
    let db     = state.db.lock().unwrap();
    let number: i64 = db.query_row(
        "SELECT COALESCE(MAX(number),0)+1 FROM tickets", [], |r| r.get(0)
    ).unwrap_or(1);

    let fields_val  = req.fields.unwrap_or(Value::Object(Default::default()));
    let fields_json = serde_json::to_string(&fields_val).unwrap();

    // Pre-assign terminal based on service -> terminal mapping
    // If the service has exactly one assigned terminal, route directly to it.
    // If multiple terminals handle this service, pick the one with fewest waiting tickets.
    // If no mapping, leave terminal_name NULL (any terminal can call it).
    let pre_assigned_terminal: Option<String> = {
        let st = state.service_terminals.lock().unwrap();
        let assigned: Vec<&String> = st.iter()
            .filter(|(svc, _)| *svc == &req.service)
            .flat_map(|(_, terms)| terms.iter())
            .collect();
        if assigned.is_empty() {
            None
        } else if assigned.len() == 1 {
            Some(assigned[0].clone())
        } else {
            // Pick terminal with fewest waiting tickets pre-assigned to it
            assigned.iter().min_by_key(|t| {
                db.query_row(
                    "SELECT COUNT(*) FROM tickets WHERE status='waiting' AND terminal_name=?1",
                    params![t.as_str()], |r| r.get::<_, i64>(0)
                ).unwrap_or(0)
            }).map(|t| t.to_string())
        }
    };

    let ticket = Ticket {
        id:            Uuid::new_v4().to_string(),
        number,
        service:       req.service,
        name:          req.name,
        phone:         req.phone,
        status:        "waiting".into(),
        fields:        fields_val,
        device_id:     Some(req.device_id),
        terminal_name: pre_assigned_terminal.clone(),
        created_at:    Utc::now().to_rfc3339(),
        synced:        false,
        rating:        None,
        priority:      false,
    };

    db.execute(
        "INSERT INTO tickets (id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,0)",
        params![ticket.id, ticket.number, ticket.service, ticket.name,
                ticket.phone, ticket.status, fields_json, ticket.device_id,
                ticket.terminal_name, ticket.created_at],
    ).unwrap();

    let (queue, all, served) = fetch_all(&db);
    drop(db);
    let _ = state.tx.send(serde_json::to_string(&QueueEvent {
        event: "joined".into(), ticket: Some(ticket.clone()), queue, all, served,
    }).unwrap());
    (StatusCode::CREATED, Json(ticket))
}

async fn api_queue(State(state): State<Arc<AppState>>) -> Json<Vec<Ticket>> {
    Json(fetch_waiting(&state.db.lock().unwrap()))
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<Arc<AppState>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(mut socket: WebSocket, state: Arc<AppState>) {
    let mut rx = state.tx.subscribe();
    let (queue, all, served) = fetch_all(&state.db.lock().unwrap());
    let _ = socket.send(Message::Text(
        serde_json::to_string(&QueueEvent {
            event: "init".into(), ticket: None, queue, all, served,
        }).unwrap().into()
    )).await;
    loop {
        tokio::select! {
            Ok(msg) = rx.recv() => {
                if socket.send(Message::Text(msg.into())).await.is_err() { break; }
            }
            Some(Ok(ax_extract_ws::Message::Close(_))) = socket.recv() => break,
            else => break,
        }
    }
}

// -- Helpers ------------------------------------------------------------------

fn fetch_waiting(db: &Connection) -> Vec<Ticket> {
    let mut s = db.prepare(
        "SELECT id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced,rating,priority
         FROM tickets WHERE status='waiting' ORDER BY number ASC"
    ).unwrap();
    s.query_map([], row_to_ticket).unwrap().filter_map(|r| r.ok()).collect()
}

fn fetch_all(db: &Connection) -> (Vec<Ticket>, Vec<Ticket>, i64) {
    let mut s = db.prepare(
        "SELECT id,number,service,name,phone,status,fields,device_id,terminal_name,created_at,synced,rating,priority
         FROM tickets ORDER BY number ASC"
    ).unwrap();
    let all: Vec<Ticket> = s.query_map([], row_to_ticket).unwrap().filter_map(|r| r.ok()).collect();
    let queue  = all.iter().filter(|t| t.status == "waiting").cloned().collect();
    let served = all.iter().filter(|t| t.status != "waiting").count() as i64;
    (queue, all, served)
}

fn row_to_ticket(row: &rusqlite::Row) -> rusqlite::Result<Ticket> {
    let fields: Value = row.get::<_, Option<String>>(6)
        .ok().flatten()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(Value::Object(Default::default()));

    Ok(Ticket {
        id:            row.get(0)?,
        number:        row.get(1)?,
        service:       row.get(2)?,
        name:          row.get(3)?,
        phone:         row.get(4).ok(),
        status:        row.get(5)?,
        fields,
        device_id:     row.get(7).ok(),
        terminal_name: row.get(8).ok(),
        created_at:    row.get(9)?,
        synced:        row.get::<_, i64>(10).unwrap_or(0) == 1,
        rating:        row.get(11).ok(),
        priority:      row.get::<_, i64>(12).unwrap_or(0) == 1,
    })
}

fn best_local_ip() -> std::net::IpAddr {
    use std::net::IpAddr;
    // On Android, wlan0 is the WiFi interface
    #[cfg(target_os = "android")]
    const PREFER: &[&str] = &["wlan","wlan0","wifi","eth","rmnet"];
    #[cfg(not(target_os = "android"))]
    const PREFER: &[&str] = &["wi-fi","wifi","wlan","ethernet","eth","en0","en1","wlp"];
    const SKIP:   &[&str] = &["loopback","vethernet","veth","docker","wsl","hyper","vmware","virtualbox","pseudo","dummy","tun","p2p"];
    
    if let Ok(ifaces) = list_afinet_netifas() {
        for (name, ip) in &ifaces {
            let l = name.to_lowercase();
            if SKIP.iter().any(|s| l.contains(s)) { continue; }
            if let IpAddr::V4(v4) = ip {
                if !v4.is_loopback() && !v4.is_link_local() && PREFER.iter().any(|p| l.contains(p)) {
                    return *ip;
                }
            }
        }
        for (name, ip) in &ifaces {
            let l = name.to_lowercase();
            if SKIP.iter().any(|s| l.contains(s)) { continue; }
            if let IpAddr::V4(v4) = ip {
                if !v4.is_loopback() && !v4.is_link_local() { return *ip; }
            }
        }
    }
    local_ip().unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::new(127,0,0,1)))
}



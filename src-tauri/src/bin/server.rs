use offload_lib::{server, AppState, init_db};
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let db_path = std::env::temp_dir().join("offload-dev.db");
    let conn = Connection::open(&db_path).expect("open db");
    init_db(&conn);

    let (tx, _) = broadcast::channel(64);
    let state = Arc::new(AppState {
        db:          Mutex::new(conn),
        tx,
        cloud_url:   Mutex::new(None),
        cloud_token: Mutex::new(None),
        services:          Mutex::new(vec![
            "General".into(), "Billing".into(),
            "Support".into(),  "Returns".into(),
        ]),
        terminals:         Mutex::new(vec![
            "Counter 1".into(), "Counter 2".into(),
        ]),
        fields:            Mutex::new(serde_json::json!({})),
        queue_config:      Mutex::new(serde_json::json!({ "phone_enabled": true, "phone_required": false })),
        admin_password:    Mutex::new(None),
        terminal_sessions: Mutex::new(std::collections::HashMap::new()),
        service_terminals: Mutex::new(std::collections::HashMap::new()),
    });

    let app      = server::build_router(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3030").await.unwrap();
    println!("✓ Axum  → http://0.0.0.0:3030  (queue joiner PWA)");
    println!("✓ Vite  → run: npm run dev      (host dashboard on :1420)");
    axum::serve(listener, app).await.unwrap();
}

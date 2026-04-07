use std::sync::{Arc, Mutex};
use rusqlite::Connection;
use tokio::sync::broadcast;

pub mod server;
pub use server::AppState;

#[cfg(target_os = "windows")]
fn setup_firewall_once() {
    use std::process::Command;
    use std::os::windows::process::CommandExt;

    // Check if rule already exists (no elevation needed for read)
    let check = Command::new("netsh")
        .args(["advfirewall", "firewall", "show", "rule", "name=Offload Queue Server"])
        .creation_flags(0x08000000)
        .output();
    let exists = check.map(|o| {
        let out = String::from_utf8_lossy(&o.stdout);
        o.status.success() && !out.contains("No rules match")
    }).unwrap_or(false);

    if !exists {
        // Self-elevate via PowerShell Start-Process -Verb RunAs
        let script = "netsh advfirewall firewall add rule name='Offload Queue Server' dir=in action=allow protocol=TCP localport=3030; \
                      netsh advfirewall firewall add rule name='Offload Queue Server Out' dir=out action=allow protocol=TCP localport=3030";
        let _ = Command::new("powershell")
            .args([
                "-NoProfile", "-ExecutionPolicy", "Bypass",
                "-Command",
                &format!("Start-Process powershell -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command \"{}\"'", script),
            ])
            .creation_flags(0x08000000)
            .spawn();
    }
}

#[cfg(not(target_os = "windows"))]
fn setup_firewall_once() {}

pub fn init_db(conn: &Connection) {
    // 1. Initial table creation
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS tickets (
            id         TEXT PRIMARY KEY,
            number     INTEGER NOT NULL,
            service    TEXT NOT NULL,
            name       TEXT NOT NULL,
            status     TEXT NOT NULL DEFAULT 'waiting',
            created_at TEXT NOT NULL,
            synced     INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS queues (
            id         TEXT PRIMARY KEY,
            name       TEXT NOT NULL,
            services   TEXT NOT NULL,
            fields     TEXT NOT NULL DEFAULT '{}',
            terminals  TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL
        );
    ").expect("db basic init failed");

    // 2. Migrations (Adding columns if they don't exist)
    let columns = vec![
        ("tickets", "fields",        "TEXT NOT NULL DEFAULT '{}'"),
        ("tickets", "device_id",     "TEXT"),
        ("tickets", "terminal_name", "TEXT"),
        ("tickets", "phone",         "TEXT"),
        ("queues",  "terminals",     "TEXT NOT NULL DEFAULT '[]'"),
        ("tickets", "rating",        "INTEGER"),
        ("tickets", "priority",       "INTEGER NOT NULL DEFAULT 0"),
    ];

    for (table, col, def) in columns {
        let exists: i64 = conn.query_row(
            &format!("SELECT count(*) FROM pragma_table_info('{}') WHERE name='{}'", table, col),
            [],
            |r| r.get(0)
        ).unwrap_or(0);

        if exists == 0 {
            let _ = conn.execute(&format!("ALTER TABLE {} ADD COLUMN {} {}", table, col, def), []);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Use a persistent app data directory for the DB
    let db_path = std::env::temp_dir().join("offload.db");
    let conn = Connection::open(&db_path).expect("open db");
    init_db(&conn);
    setup_firewall_once();

    let (tx, _) = broadcast::channel(64);
    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        tx,
        cloud_url:      Mutex::new(None),
        cloud_token:    Mutex::new(None),
        services:          Mutex::new(vec![]),
        terminals:         Mutex::new(vec![]),
        fields:            Mutex::new(serde_json::Value::Object(Default::default())),
        queue_config:      Mutex::new(serde_json::json!({ "phone_enabled": true, "phone_required": false })),
        admin_password:    Mutex::new(None),
        terminal_sessions: Mutex::new(std::collections::HashMap::new()),
        service_terminals: Mutex::new(std::collections::HashMap::new()),
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            server::start_server,
            server::stop_server,
            server::call_next,
            server::clear_queue,
            server::sync_to_cloud,
            server::save_queue,
            server::load_queues,
            server::delete_queue
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

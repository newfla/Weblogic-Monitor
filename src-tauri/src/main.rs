#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::{login, get_servers, get_bridges, get_jms_queues, get_jms_messages};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::builder()
                .with_default_directive(if cfg!(debug_assertions) {
                    "debug".parse().unwrap()
                } else {
                    "info".parse().unwrap()
                })
                .from_env_lossy(),
        )
        .init();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![login, get_servers, get_bridges, get_jms_queues, get_jms_messages])
        .run(tauri::generate_context!())
        .expect("errore durante l'avvio di Tauri");
}

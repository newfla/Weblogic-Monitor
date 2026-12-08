#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::{login, get_servers, get_bridges, get_jms_queues, get_jms_messages, move_jms_messages};

fn main() {
    let mut env_filter = tracing_subscriber::EnvFilter::builder()
        .with_default_directive("info".parse().unwrap())
        .from_env_lossy();

    if cfg!(debug_assertions) {
        // In dev: debug solo per il nostro crate, info per le dipendenze (hyper, reqwest, ...)
        env_filter = env_filter
            .add_directive("weblogic_monitor=debug".parse().unwrap());
    }

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .init();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![login, get_servers, get_bridges, get_jms_queues, get_jms_messages, move_jms_messages])
        .run(tauri::generate_context!())
        .expect("errore durante l'avvio di Tauri");
}

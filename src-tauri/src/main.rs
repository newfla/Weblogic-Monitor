#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::{login, get_servers, get_bridges, get_jms_queues, get_jms_messages};

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![login, get_servers, get_bridges, get_jms_queues, get_jms_messages])
        .run(tauri::generate_context!())
        .expect("errore durante l'avvio di Tauri");
}

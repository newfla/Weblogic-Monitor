#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::{
    force_shutdown_server, get_bridges, get_jms_messages, get_jms_queues, get_servers, login,
    move_jms_messages, shutdown_server, start_server,
    get_settings_defaults, get_settings_user, save_settings_user, reset_settings_user,
};

fn main() {
    let mut env_filter = tracing_subscriber::EnvFilter::builder()
        .with_default_directive("info".parse().unwrap())
        .from_env_lossy();

    if cfg!(debug_assertions) {
        // In dev: debug only for our crate, info for dependencies (hyper, reqwest, ...)
        env_filter = env_filter.add_directive("weblogic_monitor=debug".parse().unwrap());
    }

    tracing_subscriber::fmt().with_env_filter(env_filter).init();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            login,
            get_servers,
            get_bridges,
            get_jms_queues,
            get_jms_messages,
            move_jms_messages,
            start_server,
            shutdown_server,
            force_shutdown_server,
            get_settings_defaults,
            get_settings_user,
            save_settings_user,
            reset_settings_user
        ])
        .run(tauri::generate_context!())
        .expect("error during Tauri startup");
}

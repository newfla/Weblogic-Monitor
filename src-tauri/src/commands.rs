use base64::Engine;
use reqwest::header::{AUTHORIZATION, ACCEPT};
use serde::{Deserialize, Serialize};
use tauri::command;

/// Result type for Tauri commands.
pub type CommandResult<T> = Result<T, String>;

/// Information about a WebLogic server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub name: String,
    pub state: String,
    pub port: u16,
    pub machine: String,
}

/// Build a Basic Authorization header value.
fn basic_auth_header(user: &str, password: &str) -> String {
    let credentials = format!("{}:{}", user, password);
    let encoded = base64::engine::general_purpose::STANDARD.encode(credentials.as_bytes());
    format!("Basic {}", encoded)
}

/// Make an authenticated GET request to a WebLogic REST endpoint.
async fn weblogic_get(
    host: &str,
    user: &str,
    password: &str,
    path: &str,
) -> CommandResult<reqwest::Response> {
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Errore creazione client HTTP: {}", e))?;

    let url = if host.starts_with("http://") || host.starts_with("https://") {
        format!("{}{}", host, path)
    } else {
        format!("http://{}{}", host, path)
    };

    let response = client
        .get(&url)
        .header(AUTHORIZATION, basic_auth_header(user, password))
        .header(ACCEPT, "application/json")
        .send()
        .await
        .map_err(|e| format!("Errore di connessione a WebLogic: {}", e))?;

    Ok(response)
}

/// Test authentication against WebLogic Admin Server.
/// Tries domainRuntime, then serverRuntime as fallback.
#[command]
pub async fn login(host: String, user: String, password: String) -> CommandResult<String> {
    let endpoints = [
        "/management/weblogic/latest/domainRuntime",
        "/management/weblogic/latest/serverRuntime",
    ];

    for path in endpoints {
        eprintln!("[weblogic-monitor] trying login endpoint: {}://{}{}", if host.contains("https") { "https" } else { "http" }, host, path);

        match weblogic_get(&host, &user, &password, path).await {
            Ok(response) => {
                let status = response.status();
                eprintln!("[weblogic-monitor] login endpoint {} returned HTTP {}", path, status.as_u16());
                if status.is_success() {
                    return Ok("ok".to_string());
                } else if status == reqwest::StatusCode::UNAUTHORIZED {
                    return Err("Credenziali non valide".to_string());
                } else {
                    return Err(format!("WebLogic ha risposto con errore HTTP {} su {}", status.as_u16(), path));
                }
            }
            Err(e) => {
                eprintln!("[weblogic-monitor] login endpoint {} failed: {}", path, e);
                // continue to next endpoint
            }
        }
    }

    Err("Impossibile contattare WebLogic su nessuno degli endpoint disponibili".to_string())
}

/// Retrieve the list of servers and their states from WebLogic.
#[command]
pub async fn get_servers(
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<ServerInfo>> {
    let response = weblogic_get(
        &host,
        &user,
        &password,
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes",
    )
    .await?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "Impossibile ottenere i server: HTTP {}",
            status.as_u16()
        ));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Errore parsing risposta JSON: {}", e))?;

    // Navigate the WebLogic REST JSON structure.
    // serverLifeCycleRuntimes returns an object with "items" array.
    let items = body
        .pointer("/items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Risposta WebLogic non contiene 'items'".to_string())?;

    let mut servers: Vec<ServerInfo> = Vec::new();

    for item in items {
        let name = item
            .pointer("/name")
            .and_then(|v| v.as_str())
            .unwrap_or("sconosciuto")
            .to_string();

        let state = item
            .pointer("/state")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN")
            .to_string();

        // WebLogic 14.1.2 may expose listenPort and machine under different paths.
        let port = item
            .pointer("/listenPort")
            .and_then(|v| v.as_u64())
            .unwrap_or(7001) as u16;

        let machine = item
            .pointer("/machine")
            .and_then(|v| v.as_str())
            .unwrap_or("localhost")
            .to_string();

        servers.push(ServerInfo {
            name,
            state,
            port,
            machine,
        });
    }

    Ok(servers)
}

/// Information about a WebLogic messaging bridge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeInfo {
    pub name: String,
    pub server: String,
    pub state: String,
}

/// Estrae i nomi dei server dalla risposta serverLifeCycleRuntimes.
fn extract_server_names(body: serde_json::Value) -> CommandResult<Vec<String>> {
    let items = body
        .pointer("/items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Risposta WebLogic non contiene 'items'".to_string())?;

    let mut names: Vec<String> = Vec::new();

    for item in items {
        let name = item
            .pointer("/name")
            .and_then(|v| v.as_str())
            .unwrap_or("sconosciuto")
            .to_string();
        names.push(name);
    }

    Ok(names)
}

/// Estrae i bridge da una risposta JSON di serverRuntimes/<server>/messagingBridgeRuntimes.
/// Aggiunge il nome del server a ogni bridge.
fn parse_bridges_for_server(
    body: serde_json::Value,
    server_name: &str,
) -> CommandResult<Vec<BridgeInfo>> {
    let items = body
        .pointer("/items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("Risposta WebLogic per {} non contiene 'items'", server_name))?;

    let mut bridges: Vec<BridgeInfo> = Vec::new();

    for item in items {
        let name = item
            .pointer("/name")
            .and_then(|v| v.as_str())
            .unwrap_or("sconosciuto")
            .to_string();

        let state = item
            .pointer("/state")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN")
            .to_string();

        bridges.push(BridgeInfo {
            name,
            server: server_name.to_string(),
            state,
        });
    }

    Ok(bridges)
}

/// Retrieve the list of messaging bridges and their states from WebLogic.
/// Per ogni server del dominio (recuperato via serverLifeCycleRuntimes),
/// chiama serverRuntimes/<SERVER>/messagingBridgeRuntimes.
#[command]
pub async fn get_bridges(
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<BridgeInfo>> {
    // 1. Recupera la lista dei server dal dominio.
    let servers_response = weblogic_get(
        &host,
        &user,
        &password,
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes",
    )
    .await
    .map_err(|e| format!("Impossibile contattare WebLogic per ottenere i server: {}", e))?;

    if !servers_response.status().is_success() {
        return Err(format!(
            "Impossibile ottenere i server: HTTP {}",
            servers_response.status().as_u16()
        ));
    }

    let servers_body: serde_json::Value = servers_response
        .json()
        .await
        .map_err(|e| format!("Errore parsing risposta server: {}", e))?;

    let server_names = extract_server_names(servers_body)?;

    if server_names.is_empty() {
        return Ok(vec![]);
    }

    // 2. Per ogni server, recupera i bridge.
    let mut all_bridges: Vec<BridgeInfo> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for server_name in &server_names {
        let path = format!(
            "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/messagingBridgeRuntimes",
            server_name
        );

        eprintln!("[weblogic-monitor] trying bridge endpoint: http://{}{}", host, path);

        match weblogic_get(&host, &user, &password, &path).await {
            Ok(response) => {
                let status = response.status();
                if status.is_success() {
                    let body: serde_json::Value = response
                        .json()
                        .await
                        .map_err(|e| format!("Errore parsing bridge per {}: {}", server_name, e))?;
                    match parse_bridges_for_server(body, server_name) {
                        Ok(mut bridges) => all_bridges.append(&mut bridges),
                        Err(e) => errors.push(format!("{}: {}", server_name, e)),
                    }
                } else if status == reqwest::StatusCode::UNAUTHORIZED {
                    return Err("Credenziali non valide".to_string());
                } else if status.as_u16() == 404 {
                    // Il server non ha bridge configurati: saltalo silenziosamente.
                    eprintln!(
                        "[weblogic-monitor] server {} non ha bridge (HTTP 404)",
                        server_name
                    );
                } else {
                    errors.push(format!(
                        "{}: HTTP {}",
                        server_name,
                        status.as_u16()
                    ));
                }
            }
            Err(e) => {
                eprintln!(
                    "[weblogic-monitor] bridge endpoint for {} failed: {}",
                    server_name,
                    e
                );
                errors.push(format!("{}: {}", server_name, e));
            }
        }
    }

    if all_bridges.is_empty() && !errors.is_empty() {
        return Err(format!(
            "Impossibile ottenere i bridge: {}",
            errors.join(", ")
        ));
    }

    Ok(all_bridges)
}

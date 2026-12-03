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

/// Parse una risposta JSON WebLogic contenente un array "items" di bridge.
fn parse_bridges_from_json(body: serde_json::Value) -> CommandResult<Vec<BridgeInfo>> {
    let items = body
        .pointer("/items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Risposta WebLogic non contiene 'items'".to_string())?;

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

        let server = item
            .pointer("/server")
            .and_then(|v| v.as_str())
            .unwrap_or("sconosciuto")
            .to_string();

        bridges.push(BridgeInfo { name, server, state });
    }

    Ok(bridges)
}

/// Retrieve the list of messaging bridges and their states from WebLogic.
/// Prova più endpoint REST in sequenza (fallback se uno non è esposto).
#[command]
pub async fn get_bridges(
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<BridgeInfo>> {
    let endpoints = [
        "/management/weblogic/latest/domainRuntime/messagingBridges",
        "/management/weblogic/latest/domainRuntime/messagingBridgeRuntimes",
        "/management/weblogic/latest/domainRuntime/JMSRuntime/messagingBridges",
    ];

    let mut last_error = String::new();

    for path in endpoints {
        eprintln!("[weblogic-monitor] trying bridge endpoint: http://{}{}", host, path);

        match weblogic_get(&host, &user, &password, path).await {
            Ok(response) => {
                let status = response.status();
                eprintln!(
                    "[weblogic-monitor] bridge endpoint {} returned HTTP {}",
                    path,
                    status.as_u16()
                );
                if status.is_success() {
                    let body: serde_json::Value = response
                        .json()
                        .await
                        .map_err(|e| format!("Errore parsing risposta JSON: {}", e))?;
                    return parse_bridges_from_json(body);
                } else if status == reqwest::StatusCode::UNAUTHORIZED {
                    return Err("Credenziali non valide".to_string());
                } else {
                    last_error = format!(
                        "WebLogic ha risposto con errore HTTP {} su {}",
                        status.as_u16(),
                        path
                    );
                }
            }
            Err(e) => {
                eprintln!("[weblogic-monitor] bridge endpoint {} failed: {}", path, e);
                last_error = format!("Errore su {}: {}", path, e);
            }
        }
    }

    Err(format!(
        "Impossibile ottenere i bridge: {}",
        last_error
    ))
}

use base64::Engine;
use reqwest::header::{ACCEPT, AUTHORIZATION};
use serde::{Deserialize, Serialize};
use tauri::{command, Manager, Runtime};

/// Application name sent in the X-Requested-By header required by WebLogic.
const APP_REQUESTED_BY: &str = "WebLogic Monitor";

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
async fn weblogic_get<R: Runtime>(
    host: &str,
    user: &str,
    password: &str,
    path: &str,
    timeout_sec: u64,
) -> CommandResult<reqwest::Response> {
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(std::time::Duration::from_secs(timeout_sec))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let url = if path.starts_with("http://") || path.starts_with("https://") {
        path.to_string()
    } else if host.starts_with("http://") || host.starts_with("https://") {
        format!("{}{}", host, path)
    } else {
        format!("http://{}{}", host, path)
    };

    tracing::debug!("[weblogic-monitor] GET {}", url);

    let response = client
        .get(&url)
        .header(AUTHORIZATION, basic_auth_header(user, password))
        .header(ACCEPT, "application/json")
        .header("X-Requested-By", APP_REQUESTED_BY)
        .send()
        .await
        .map_err(|e| format!("Failed to connect to WebLogic: {}", e))?;

    tracing::debug!(
        "[weblogic-monitor] GET {} -> HTTP {}",
        url,
        response.status().as_u16()
    );

    Ok(response)
}

/// Test authentication against WebLogic Admin Server.
/// Tries domainRuntime, then serverRuntime as fallback.
#[command]
pub async fn login<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
) -> CommandResult<String> {
    let settings = load_settings(&app).await?;
    let endpoints = [
        "/management/weblogic/latest/domainRuntime",
        "/management/weblogic/latest/serverRuntime",
    ];

    for path in endpoints {
        tracing::info!(
            "[weblogic-monitor] trying login endpoint: {}://{}{}",
            if host.contains("https") {
                "https"
            } else {
                "http"
            },
            host,
            path
        );

        match weblogic_get::<R>(&host, &user, &password, path, settings.http_get_timeout_sec as u64).await {
            Ok(response) => {
                let status = response.status();
                tracing::info!(
                    "[weblogic-monitor] login endpoint {} returned HTTP {}",
                    path,
                    status.as_u16()
                );
                if status.is_success() {
                    return Ok("ok".to_string());
                } else if status == reqwest::StatusCode::UNAUTHORIZED {
                    return Err("Invalid credentials".to_string());
                } else {
                    return Err(format!(
                        "WebLogic responded with HTTP error {} on {}",
                        status.as_u16(),
                        path
                    ));
                }
            }
            Err(e) => {
                tracing::info!("[weblogic-monitor] login endpoint {} failed: {}", path, e);
                // continue to next endpoint
            }
        }
    }

    Err("Unable to reach WebLogic on any available endpoint".to_string())
}

/// Retrieve the list of servers and their states from WebLogic.
#[command]
pub async fn get_servers<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<ServerInfo>> {
    let settings = load_settings(&app).await?;
    let response = weblogic_get::<R>(
        &host,
        &user,
        &password,
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes",
        settings.http_get_timeout_sec as u64,
    )
    .await?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!("Failed to get servers: HTTP {}", status.as_u16()));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Error parsing JSON response: {}", e))?;

    // Navigate the WebLogic REST JSON structure.
    // serverLifeCycleRuntimes returns an object with "items" array.
    let items = body
        .pointer("/items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "WebLogic response does not contain 'items'".to_string())?;

    let mut servers: Vec<ServerInfo> = Vec::new();

    for item in items {
        let name = item
            .pointer("/name")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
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

/// Start a WebLogic server via serverLifeCycleRuntimes start operation.
#[command]
pub async fn start_server<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
    server_name: String,
) -> CommandResult<String> {
    let settings = load_settings(&app).await?;
    let path = format!(
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes/{}/start",
        server_name
    );

    let response = weblogic_post_with_headers::<R>(
        &host,
        &user,
        &password,
        &path,
        Some(serde_json::json!({})),
        Some(vec![("Prefer", "respond-async")]),
        settings.http_post_timeout_sec as u64,
    )
    .await?;

    let status = response.status();
    if !status.is_success() {
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err("Invalid credentials".to_string());
        }
        let error_body = response.text().await.unwrap_or_default();
        return Err(format!(
            "Failed to start server {}: HTTP {} - {}",
            server_name,
            status.as_u16(),
            error_body
        ));
    }

    Ok("ok".to_string())
}

/// Shutdown a WebLogic server gracefully via serverLifeCycleRuntimes shutdown operation.
#[command]
pub async fn shutdown_server<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
    server_name: String,
) -> CommandResult<String> {
    let settings = load_settings(&app).await?;
    let path = format!(
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes/{}/shutdown",
        server_name
    );

    let response = weblogic_post_with_headers::<R>(
        &host,
        &user,
        &password,
        &path,
        Some(serde_json::json!({
            "timeout": settings.shutdown_timeout_sec,
            "ignoreSessions": true
        })),
        Some(vec![("Prefer", "respond-async")]),
        settings.http_post_timeout_sec as u64,
    )
    .await?;

    let status = response.status();
    if !status.is_success() {
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err("Invalid credentials".to_string());
        }
        let error_body = response.text().await.unwrap_or_default();
        return Err(format!(
            "Failed to shutdown server {}: HTTP {} - {}",
            server_name,
            status.as_u16(),
            error_body
        ));
    }

    Ok("ok".to_string())
}

/// Force shutdown a WebLogic server immediately via serverLifeCycleRuntimes forceShutdown operation.
#[command]
pub async fn force_shutdown_server<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
    server_name: String,
) -> CommandResult<String> {
    let settings = load_settings(&app).await?;
    let path = format!(
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes/{}/forceShutdown",
        server_name
    );

    let response = weblogic_post_with_headers::<R>(
        &host,
        &user,
        &password,
        &path,
        Some(serde_json::json!({})),
        Some(vec![("Prefer", "respond-async")]),
        settings.http_post_timeout_sec as u64,
    )
    .await?;

    let status = response.status();
    if !status.is_success() {
        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err("Invalid credentials".to_string());
        }
        let error_body = response.text().await.unwrap_or_default();
        return Err(format!(
            "Failed to force shutdown server {}: HTTP {} - {}",
            server_name,
            status.as_u16(),
            error_body
        ));
    }

    Ok("ok".to_string())
}

/// Information about a WebLogic messaging bridge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeInfo {
    pub name: String,
    pub server: String,
    pub state: String,
}

/// Extract server names from the serverLifeCycleRuntimes response.
fn extract_server_names(body: serde_json::Value) -> CommandResult<Vec<String>> {
    let items = body
        .pointer("/items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "WebLogic response does not contain 'items'".to_string())?;

    let mut names: Vec<String> = Vec::new();

    for item in items {
        let name = item
            .pointer("/name")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        names.push(name);
    }

    Ok(names)
}

/// Extract bridges from a serverRuntimes/<server>/messagingBridgeRuntimes JSON response.
/// Adds the server name to each bridge.
fn parse_bridges_for_server(
    body: serde_json::Value,
    server_name: &str,
) -> CommandResult<Vec<BridgeInfo>> {
    let items = body
        .pointer("/items")
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            format!(
                "WebLogic response for {} does not contain 'items'",
                server_name
            )
        })?;

    let mut bridges: Vec<BridgeInfo> = Vec::new();

    for item in items {
        let name = item
            .pointer("/name")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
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
/// For each server in the domain (retrieved via serverLifeCycleRuntimes),
/// calls serverRuntimes/<SERVER>/messagingBridgeRuntimes.
#[command]
pub async fn get_bridges<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<BridgeInfo>> {
    let settings = load_settings(&app).await?;
    // 1. Retrieve the list of servers from the domain.
    let servers_response = weblogic_get::<R>(
        &host,
        &user,
        &password,
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes",
        settings.http_get_timeout_sec as u64,
    )
    .await
    .map_err(|e| format!("Unable to contact WebLogic to get servers: {}", e))?;

    if !servers_response.status().is_success() {
        return Err(format!(
            "Failed to get servers: HTTP {}",
            servers_response.status().as_u16()
        ));
    }

    let servers_body: serde_json::Value = servers_response
        .json()
        .await
        .map_err(|e| format!("Error parsing server response: {}", e))?;

    let server_names = extract_server_names(servers_body)?;

    if server_names.is_empty() {
        return Ok(vec![]);
    }

    // 2. For each server, retrieve the bridges.
    let mut all_bridges: Vec<BridgeInfo> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for server_name in &server_names {
        let path = format!(
            "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/messagingBridgeRuntimes",
            server_name
        );

        tracing::info!(
            "[weblogic-monitor] trying bridge endpoint: http://{}{}",
            host,
            path
        );

        match weblogic_get::<R>(&host, &user, &password, &path, settings.http_get_timeout_sec as u64).await {
            Ok(response) => {
                let status = response.status();
                if status.is_success() {
                    let body: serde_json::Value = response
                        .json()
                        .await
                        .map_err(|e| format!("Error parsing bridge for {}: {}", server_name, e))?;
                    match parse_bridges_for_server(body, server_name) {
                        Ok(mut bridges) => all_bridges.append(&mut bridges),
                        Err(e) => errors.push(format!("{}: {}", server_name, e)),
                    }
                } else if status == reqwest::StatusCode::UNAUTHORIZED {
                    return Err("Invalid credentials".to_string());
                } else if status.as_u16() == 404 {
                    // The server has no bridges configured: skip silently.
                    tracing::info!(
                        "[weblogic-monitor] server {} has no bridges (HTTP 404)",
                        server_name
                    );
                } else {
                    errors.push(format!("{}: HTTP {}", server_name, status.as_u16()));
                }
            }
            Err(e) => {
                tracing::info!(
                    "[weblogic-monitor] bridge endpoint for {} failed: {}",
                    server_name,
                    e
                );
                errors.push(format!("{}: {}", server_name, e));
            }
        }
    }

    if all_bridges.is_empty() && !errors.is_empty() {
        return Err(format!("Failed to get bridges: {}", errors.join(", ")));
    }

    Ok(all_bridges)
}

/// Information about a JMS queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JmsQueueInfo {
    pub name: String,
    pub server: String,
    pub messages_count: u32,
    // Internal fields to build the REST path for get_jms_messages.
    pub physical_server: String,
    pub jms_server: String,
    // Full queue name as returned by WebLogic (e.g., module!string@real_queue_name).
    pub full_name: String,
    // JNDI name of the queue (e.g., jms.module.MyQueue) for operations like moveJMSMessages.
    pub jndi_name: String,
    // destinationID for moveMessages operation (extracted from destinationID field in JMSDestinations response)
    pub destination_id: String,
}

/// Information about a single JMS message.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JmsMessageInfo {
    pub jms_message_id: String,
    pub body: Option<String>,
    pub header: Option<String>,
    pub error: Option<String>,
}

/// Make an authenticated POST request to a WebLogic REST endpoint.
async fn weblogic_post<R: Runtime>(
    host: &str,
    user: &str,
    password: &str,
    path: &str,
    json_body: Option<serde_json::Value>,
    timeout_sec: u64,
) -> CommandResult<reqwest::Response> {
    weblogic_post_with_headers::<R>(host, user, password, path, json_body, None, timeout_sec).await
}

/// Make an authenticated POST request to a WebLogic REST endpoint with custom headers.
async fn weblogic_post_with_headers<R: Runtime>(
    host: &str,
    user: &str,
    password: &str,
    path: &str,
    json_body: Option<serde_json::Value>,
    extra_headers: Option<Vec<(&str, &str)>>,
    timeout_sec: u64,
) -> CommandResult<reqwest::Response> {
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(std::time::Duration::from_secs(timeout_sec))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let url = if host.starts_with("http://") || host.starts_with("https://") {
        format!("{}{}", host, path)
    } else {
        format!("http://{}{}", host, path)
    };

    tracing::debug!("[weblogic-monitor] POST {} body={:?}", url, json_body);

    let mut request = client
        .post(&url)
        .header(AUTHORIZATION, basic_auth_header(user, password))
        .header(ACCEPT, "application/json")
        .header("Content-Type", "application/json")
        .header("X-Requested-By", APP_REQUESTED_BY);

    if let Some(headers) = extra_headers {
        for (key, value) in headers {
            request = request.header(key, value);
        }
    }

    if let Some(body) = json_body {
        request = request.json(&body);
    }

    let response = request
        .send()
        .await
        .map_err(|e| format!("Failed to connect to WebLogic: {}", e))?;

    tracing::debug!(
        "[weblogic-monitor] POST {} -> HTTP {}",
        url,
        response.status().as_u16()
    );

    Ok(response)
}

/// Reference to a JMS server with name and href link.
#[derive(Debug, Clone)]
pub struct JmsServerRef {
    pub name: String,
    pub href: String,
}

/// Extract JMS servers (name and href link) from a JMSServers response.
fn extract_jms_server_refs(body: serde_json::Value) -> Vec<JmsServerRef> {
    body.pointer("/items")
        .and_then(|v| v.as_array())
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|item| {
            let name = item.pointer("/name").and_then(|v| v.as_str())?;
            let href = item.pointer("/links/0/href").and_then(|v| v.as_str())?;
            Some(JmsServerRef {
                name: name.to_string(),
                href: href.to_string(),
            })
        })
        .collect()
}

/// Extract queues from a JMSDestinations response, assigning them to the specified JMS server.
fn parse_jms_queues_from_items(
    items: &[serde_json::Value],
    server_label: &str,
    physical_server: &str,
    jms_server_raw: &str,
) -> Vec<JmsQueueInfo> {
    let mut queues: Vec<JmsQueueInfo> = Vec::new();

    for item in items {
        let name_raw = item
            .pointer("/name")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        // Keep only what's to the right of the last '@' (e.g., real_queue_name).
        let name = name_raw.rsplit('@').next().unwrap_or(name_raw).to_string();

        // messagesCurrentCount is the WebLogic field for unconsumed messages.
        let messages_count = item
            .pointer("/messagesCurrentCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        // Extract JNDI name from link href or jndiName field.
        // The link href format is: .../destinations/<jndi_name>
        let jndi_name = item
            .pointer("/links/0/href")
            .and_then(|v| v.as_str())
            .and_then(|href| href.split('/').next_back()) // last part of URL
            .or_else(|| item.pointer("/jndiName").and_then(|v| v.as_str()))
            .unwrap_or(&name)
            .to_string();

        // Extract destinationID from destinationID field (used for moveMessages)
        let destination_id = item
            .pointer("/destinationID")
            .and_then(|v| v.as_str())
            .unwrap_or(&jndi_name)
            .to_string();

        queues.push(JmsQueueInfo {
            name,
            server: server_label.to_string(),
            messages_count,
            physical_server: physical_server.to_string(),
            jms_server: jms_server_raw.to_string(),
            full_name: name_raw.to_string(),
            jndi_name,
            destination_id,
        });
    }

    queues
}

/// Retrieve the list of JMS queues and their unconsumed message counts.
/// WebLogic hierarchy:
///   domainRuntime.serverRuntimes.<server>.JMSRuntime.JMSServers.<jms_server>.JMSDestinations.<queue>
#[command]
pub async fn get_jms_queues<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<JmsQueueInfo>> {
    let settings = load_settings(&app).await?;
    // 1. Retrieve server names from the domain.
    let servers_response = weblogic_get::<R>(
        &host,
        &user,
        &password,
        "/management/weblogic/latest/domainRuntime/serverLifeCycleRuntimes",
        settings.http_get_timeout_sec as u64,
    )
    .await
    .map_err(|e| format!("Unable to contact WebLogic to get servers: {}", e))?;

    if !servers_response.status().is_success() {
        return Err(format!(
            "Failed to get servers: HTTP {}",
            servers_response.status().as_u16()
        ));
    }

    let servers_body: serde_json::Value = servers_response
        .json()
        .await
        .map_err(|e| format!("Error parsing server response: {}", e))?;

    let server_names = extract_server_names(servers_body)?;

    if server_names.is_empty() {
        return Ok(vec![]);
    }

    let mut all_queues: Vec<JmsQueueInfo> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    // 2. For each server, get the JMS servers.
    for server_name in &server_names {
        let jms_servers_path = format!(
            "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers",
            server_name
        );

        let jms_servers_url = if host.starts_with("http://") || host.starts_with("https://") {
            format!("{}{}", host, jms_servers_path)
        } else {
            format!("http://{}{}", host, jms_servers_path)
        };
        tracing::info!(
            "[weblogic-monitor] trying JMSServers endpoint: {}",
            jms_servers_url
        );

        let jms_servers_response =
            match weblogic_get::<R>(&host, &user, &password, &jms_servers_path, settings.http_get_timeout_sec as u64).await {
                Ok(r) => r,
                Err(e) => {
                    errors.push(format!("{}: {} on JMSServers", server_name, e));
                    continue;
                }
            };

        let jms_servers_status = jms_servers_response.status();
        if jms_servers_status.as_u16() == 404 {
            tracing::info!(
                "[weblogic-monitor] server {} has no JMSServers (HTTP 404)",
                server_name
            );
            continue;
        }
        if !jms_servers_status.is_success() {
            errors.push(format!(
                "{}: HTTP {} on JMSServers",
                server_name,
                jms_servers_status.as_u16()
            ));
            continue;
        }

        let jms_servers_body: serde_json::Value = match jms_servers_response.json().await {
            Ok(b) => b,
            Err(e) => {
                errors.push(format!(
                    "Error parsing JMSServers for {}: {}",
                    server_name, e
                ));
                continue;
            }
        };

        let jms_server_refs = extract_jms_server_refs(jms_servers_body);

        if jms_server_refs.is_empty() {
            tracing::info!("[weblogic-monitor] no JMS server found for {}", server_name);
            continue;
        }

        // 3. For each JMS server, get destinations using the link href.
        for jms_server in &jms_server_refs {
            // Build the destinations URL from the JMS server href.
            let href = jms_server.href.trim_end_matches('/');
            let destinations_url = format!("{}/destinations", href);

            tracing::info!(
                "[weblogic-monitor] trying JMSDestinations endpoint: {}",
                destinations_url
            );

            match weblogic_get::<R>(&host, &user, &password, &destinations_url, settings.http_get_timeout_sec as u64).await {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        let body: serde_json::Value = match response.json().await {
                            Ok(b) => b,
                            Err(e) => {
                                errors.push(format!(
                                    "Error parsing destinations for {}: {}",
                                    jms_server.name, e
                                ));
                                continue;
                            }
                        };

                        let empty_items: Vec<serde_json::Value> = vec![];
                        let items = body
                            .pointer("/items")
                            .and_then(|v| v.as_array())
                            .unwrap_or(&empty_items);

                        // Clean names: keep only what's to the right of the last '@'.
                        let server_name_clean = server_name
                            .rsplit('@')
                            .next()
                            .unwrap_or(server_name.as_str());
                        let jms_server_name_clean = jms_server
                            .name
                            .rsplit('@')
                            .next()
                            .unwrap_or(jms_server.name.as_str());
                        let server_label = jms_server_name_clean.to_string();
                        let queues = parse_jms_queues_from_items(
                            items,
                            &server_label,
                            server_name_clean,
                            &jms_server.name,
                        );
                        all_queues.extend(queues);
                    } else if status == reqwest::StatusCode::UNAUTHORIZED {
                        return Err("Invalid credentials".to_string());
                    } else if status.as_u16() == 404 {
                        // No destinations for this JMS server.
                        continue;
                    } else {
                        errors.push(format!(
                            "{}/JMS server {}: HTTP {} on destinations",
                            server_name,
                            jms_server.name,
                            status.as_u16()
                        ));
                    }
                }
                Err(e) => {
                    errors.push(format!(
                        "{}/JMS server {}: {} on destinations",
                        server_name, jms_server.name, e
                    ));
                }
            }
        }
    }

    if all_queues.is_empty() && !errors.is_empty() {
        return Err(format!("Failed to get JMS queues: {}", errors.join(", ")));
    }

    Ok(all_queues)
}

/// Retrieve the list of unconsumed messages for a specific JMS queue.
/// Uses the getJMSMessages operation exposed by WebLogic REST.
#[command]
pub async fn get_jms_messages<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
    queue_name: String,
    full_name: String,
    physical_server: String,
    jms_server: String,
) -> CommandResult<Vec<JmsMessageInfo>> {
    let settings = load_settings(&app).await?;
    // Hierarchical path for getJMSMessages.
    let get_messages_path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/getJMSMessages",
        physical_server, jms_server, full_name
    );

    tracing::info!("[weblogic-monitor] get_jms_messages: {}", get_messages_path);

    let response = weblogic_post::<R>(
        &host,
        &user,
        &password,
        &get_messages_path,
        Some(serde_json::json!({
            "selector": "",
            "max": settings.messages_max_count,
            "sortOn": [],
            "ascending": [true]
        })),
        settings.http_post_timeout_sec as u64,
    )
    .await?;

    if !response.status().is_success() {
        return Err(format!(
            "Failed to get messages for queue {}: HTTP {}",
            queue_name,
            response.status().as_u16()
        ));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Error parsing queue {} messages: {}", queue_name, e))?;

    // The response contains a "return" object with "jmsMessages" array.
    let message_ids = body
        .pointer("/return/jmsMessages")
        .and_then(|v| v.as_array())
        .or_else(|| body.pointer("/return").and_then(|v| v.as_array()))
        .or_else(|| body.pointer("/items").and_then(|v| v.as_array()))
        .ok_or_else(|| "getJMSMessages response does not contain message list".to_string())?;

    let mut messages: Vec<JmsMessageInfo> = Vec::new();

    for id_value in message_ids {
        let jms_message_id = id_value
            .as_str()
            .or_else(|| {
                id_value
                    .pointer("/header/jmsMessageID")
                    .and_then(|v| v.as_str())
            })
            .or_else(|| id_value.pointer("/JMSMessageID").and_then(|v| v.as_str()))
            .unwrap_or("unknown")
            .to_string();

        // Extract message header (JSON object) if present.
        let header = id_value
            .pointer("/header")
            .map(|v| serde_json::to_string(v).unwrap_or_else(|_| "{}".to_string()));

        // For each message, try to read the body with getJmsTextMessage.
        let body_result = get_jms_text_message::<R>(
            &host,
            &user,
            &password,
            &queue_name,
            &full_name,
            &physical_server,
            &jms_server,
            &jms_message_id,
            settings.http_post_timeout_sec as u64,
        )
        .await;

        match body_result {
            Ok(text) => messages.push(JmsMessageInfo {
                jms_message_id,
                body: Some(text),
                header: header.clone(),
                error: None,
            }),
            Err(e) => messages.push(JmsMessageInfo {
                jms_message_id,
                body: None,
                header: header.clone(),
                error: Some(e),
            }),
        }
    }

    Ok(messages)
}

/// Move JMS messages from one queue to another destination.
/// Uses the moveMessages operation exposed by WebLogic REST.
#[command]
#[allow(clippy::too_many_arguments)]
pub async fn move_jms_messages<R: Runtime>(
    app: tauri::AppHandle<R>,
    host: String,
    user: String,
    password: String,
    // Source queue (where messages are now)
    physical_server: String,
    jms_server: String,
    full_name: String,
    queue_name: String,
    // Target queue
    destination_id: String, // destinationID for moveMessages operation (extracted from destinationID field)
    // Messages to move
    message_ids: Vec<String>,
) -> CommandResult<String> {
    let settings = load_settings(&app).await?;
    // Input validation
    if message_ids.is_empty() {
        return Err("At least one message must be selected".to_string());
    }
    if destination_id.trim().is_empty() {
        return Err("Target destination is required".to_string());
    }

    // Path for moveMessages (WebLogic operation to move messages)
    // Signature: moveMessages(selector: string, destinationID: string, timeout: int)
    let move_path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/moveMessages",
        physical_server, jms_server, full_name
    );

    // Build JMS selector for message IDs: JMSMessageID IN ('ID1', 'ID2', ...)
    let selector = message_ids
        .iter()
        .map(|id| format!("'{}'", id.replace("'", "''")))
        .collect::<Vec<_>>()
        .join(", ");
    let selector = format!("JMSMessageID IN ({})", selector);

    let timeout = settings.messages_move_timeout_sec * 1000; // convert to milliseconds

    tracing::info!(
        "[weblogic-monitor] move_jms_messages: {} -> {} ({} messages)",
        queue_name,
        destination_id,
        message_ids.len()
    );
    tracing::debug!(
        "[weblogic-monitor] POST {} selector={} destinationID={} timeout={}",
        move_path,
        selector,
        destination_id,
        timeout
    );

    let response = weblogic_post::<R>(
        &host,
        &user,
        &password,
        &move_path,
        Some(serde_json::json!({
            "selector": selector,
            "destinationID": destination_id,
            "timeout": timeout
        })),
        settings.http_post_timeout_sec as u64,
    )
    .await?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let error_body = response.text().await.unwrap_or_default();
        tracing::error!(
            "[weblogic-monitor] moveMessages failed HTTP {}: {}",
            status,
            error_body
        );
        return Err(format!(
            "Failed to move messages from {} to {}: HTTP {} - {}",
            queue_name, destination_id, status, error_body
        ));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Error parsing moveMessages response: {}", e))?;

    tracing::info!("[weblogic-monitor] moveMessages success: {:?}", body);
    Ok("ok".to_string())
}

/// Read the text body of a single JMS message via getJmsTextMessage operation.
/// server_name is in the format "server/jms_server".
#[allow(clippy::too_many_arguments)]
async fn get_jms_text_message<R: Runtime>(
    host: &str,
    user: &str,
    password: &str,
    _queue_name: &str,
    full_name: &str,
    physical_server: &str,
    jms_server: &str,
    jms_message_id: &str,
    timeout_sec: u64,
) -> CommandResult<String> {
    let path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/getJMSTextMessage",
        physical_server, jms_server, full_name
    );

    let response = weblogic_post::<R>(
        host,
        user,
        password,
        &path,
        Some(serde_json::json!({
            "messageID": jms_message_id
        })),
        timeout_sec,
    )
    .await?;

    if !response.status().is_success() {
        return Err(format!(
            "getJmsTextMessage HTTP {} for message {}",
            response.status().as_u16(),
            jms_message_id
        ));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Error parsing message body: {}", e))?;

    // The text body is under "return.text".
    body.pointer("/return/text")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "getJMSTextMessage did not return a text body".to_string())
}

// ============================================================================
// Settings Commands
// ============================================================================

/// Application settings structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub language: String,
    // Messages
    pub messages_max_count: u32,
    pub messages_move_timeout_sec: u32,
    // Server Shutdown
    pub shutdown_timeout_sec: u32,
    // General Timeouts
    pub http_get_timeout_sec: u32,
    pub http_post_timeout_sec: u32,
}

/// Get the app local data directory.
fn settings_dir<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<std::path::PathBuf> {
    app.path().app_local_data_dir().map_err(|e| e.to_string())
}

/// Get the path to settings_defaults.json.
fn defaults_path<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<std::path::PathBuf> {
    settings_dir(app).map(|p| p.join("settings_defaults.json"))
}

/// Get the path to settings_user.json.
fn user_path<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<std::path::PathBuf> {
    settings_dir(app).map(|p| p.join("settings_user.json"))
}

/// Ensure settings_defaults.json exists, creating it with default values if missing.
async fn ensure_defaults_exists<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<()> {
    let path = defaults_path(app)?;
    if !path.exists() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create settings directory: {}", e))?;
        }
        let defaults = AppSettings {
            language: "en".to_string(),
            messages_max_count: 10000,
            messages_move_timeout_sec: 30,
            shutdown_timeout_sec: 30,
            http_get_timeout_sec: 10,
            http_post_timeout_sec: 15,
        };
        let json = serde_json::to_string_pretty(&defaults).map_err(|e| format!("Failed to serialize defaults: {}", e))?;
        std::fs::write(&path, json).map_err(|e| format!("Failed to write defaults file: {}", e))?;
    }
    Ok(())
}

/// Get the default settings.
#[command]
pub async fn get_settings_defaults<R: Runtime>(app: tauri::AppHandle<R>) -> CommandResult<AppSettings> {
    ensure_defaults_exists(&app).await?;
    let path = defaults_path(&app)?;
    let content = std::fs::read_to_string(&path).map_err(|e| format!("Failed to read defaults file: {}", e))?;
    let settings: AppSettings = serde_json::from_str(&content).map_err(|e| format!("Failed to parse defaults file: {}", e))?;
    Ok(settings)
}

/// Get the user settings (overrides). Falls back to default values if file missing.
#[command]
pub async fn get_settings_user<R: Runtime>(app: tauri::AppHandle<R>) -> CommandResult<AppSettings> {
    let path = user_path(&app)?;
    if !path.exists() {
        return Ok(AppSettings {
            language: "en".to_string(),
            messages_max_count: 10000,
            messages_move_timeout_sec: 30,
            shutdown_timeout_sec: 30,
            http_get_timeout_sec: 10,
            http_post_timeout_sec: 15,
        });
    }
    let content = std::fs::read_to_string(&path).map_err(|e| format!("Failed to read user settings file: {}", e))?;
    let settings: AppSettings = serde_json::from_str(&content).map_err(|e| format!("Failed to parse user settings file: {}", e))?;
    Ok(settings)
}

/// Save user settings overrides.
#[command]
pub async fn save_settings_user<R: Runtime>(app: tauri::AppHandle<R>, settings: AppSettings) -> CommandResult<()> {
    tracing::debug!("[weblogic-monitor] save_settings_user: {:?}", settings);
    let path = user_path(&app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create settings directory: {}", e))?;
    }
    let json = serde_json::to_string_pretty(&settings).map_err(|e| format!("Failed to serialize settings: {}", e))?;
    std::fs::write(&path, json).map_err(|e| format!("Failed to write user settings file: {}", e))?;
    Ok(())
}

/// Reset user settings by deleting the user settings file.
#[command]
pub async fn reset_settings_user<R: Runtime>(app: tauri::AppHandle<R>) -> CommandResult<()> {
    tracing::debug!("[weblogic-monitor] reset_settings_user");
    let path = user_path(&app)?;
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Failed to delete user settings file: {}", e))?;
    }
    Ok(())
}

/// Load settings from user file or return defaults.
async fn load_settings<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<AppSettings> {
    get_settings_user(app.clone()).await
}
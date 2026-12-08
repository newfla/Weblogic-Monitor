use base64::Engine;
use reqwest::header::{AUTHORIZATION, ACCEPT};
use serde::{Deserialize, Serialize};
use tauri::command;

/// Nome dell'applicativo inviato nell'header X-Requested-By richiesto da WebLogic.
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
        .map_err(|e| format!("Errore di connessione a WebLogic: {}", e))?;

    tracing::debug!("[weblogic-monitor] GET {} -> HTTP {}", url, response.status().as_u16());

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
        tracing::info!("[weblogic-monitor] trying login endpoint: {}://{}{}", if host.contains("https") { "https" } else { "http" }, host, path);

        match weblogic_get(&host, &user, &password, path).await {
            Ok(response) => {
                let status = response.status();
                tracing::info!("[weblogic-monitor] login endpoint {} returned HTTP {}", path, status.as_u16());
                if status.is_success() {
                    return Ok("ok".to_string());
                } else if status == reqwest::StatusCode::UNAUTHORIZED {
                    return Err("Credenziali non valide".to_string());
                } else {
                    return Err(format!("WebLogic ha risposto con errore HTTP {} su {}", status.as_u16(), path));
                }
            }
            Err(e) => {
                tracing::info!("[weblogic-monitor] login endpoint {} failed: {}", path, e);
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

        tracing::info!("[weblogic-monitor] trying bridge endpoint: http://{}{}", host, path);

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
                    tracing::info!(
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
        return Err(format!(
            "Impossibile ottenere i bridge: {}",
            errors.join(", ")
        ));
    }

    Ok(all_bridges)
}

/// Information about a JMS queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JmsQueueInfo {
    pub name: String,
    pub server: String,
    pub messages_count: u32,
    // Campi interni per costruire il path REST di get_jms_messages.
    pub physical_server: String,
    pub jms_server: String,
    // Nome completo della coda come restituito da WebLogic (es. modulo!stringa@vero_nome_queue).
    pub full_name: String,
    // JNDI name della coda (es. jms.module.MyQueue) per operazioni come moveJMSMessages.
    pub jndi_name: String,
    // destinationID per operazione moveMessages (estratto dal campo destinationID della risposta JMSDestinations)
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
async fn weblogic_post(
    host: &str,
    user: &str,
    password: &str,
    path: &str,
    json_body: Option<serde_json::Value>,
) -> CommandResult<reqwest::Response> {
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("Errore creazione client HTTP: {}", e))?;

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

    if let Some(body) = json_body {
        request = request.json(&body);
    }

    let response = request
        .send()
        .await
        .map_err(|e| format!("Errore di connessione a WebLogic: {}", e))?;

    tracing::debug!("[weblogic-monitor] POST {} -> HTTP {}", url, response.status().as_u16());

    Ok(response)
}

/// Riferimento a un JMS server con nome e link href.
#[derive(Debug, Clone)]
pub struct JmsServerRef {
    pub name: String,
    pub href: String,
}

/// Estrae i JMS server (nome e href del link) da una risposta JMSServers.
fn extract_jms_server_refs(body: serde_json::Value) -> Vec<JmsServerRef> {
    body.pointer("/items")
        .and_then(|v| v.as_array())
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|item| {
            let name = item.pointer("/name").and_then(|v| v.as_str())?;
            let href = item
                .pointer("/links/0/href")
                .and_then(|v| v.as_str())?;
            Some(JmsServerRef {
                name: name.to_string(),
                href: href.to_string(),
            })
        })
        .collect()
}

/// Estrae le code da una risposta JMSDestinations, assegnandole al server JMS specificato.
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
            .unwrap_or("sconosciuto");
        // Tengo solo ciò che è a destra dell'ultima '@' (es. vero_nome_queue).
        let name = name_raw.rsplit('@').next().unwrap_or(name_raw).to_string();

        // messagesCurrentCount è il campo di WebLogic per messaggi non consumati.
        let messages_count = item
            .pointer("/messagesCurrentCount")
            .and_then(|v| v.as_u64())
            .unwrap_or(0) as u32;

        // Estrae JNDI name dal link href o campo jndiName.
        // Il link href ha formato: .../destinations/<jndi_name>
        let jndi_name = item
            .pointer("/links/0/href")
            .and_then(|v| v.as_str())
            .and_then(|href| href.split('/').next_back())  // ultima parte dell'URL
            .or_else(|| item.pointer("/jndiName").and_then(|v| v.as_str()))
            .unwrap_or(&name)
            .to_string();

        // Estrae destinationID dal campo destinationID (usato per moveMessages)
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
/// Gerarchia WebLogic:
///   domainRuntime.serverRuntimes.<server>.JMSRuntime.JMSServers.<jms_server>.JMSDestinations.<queue>
#[command]
pub async fn get_jms_queues(
    host: String,
    user: String,
    password: String,
) -> CommandResult<Vec<JmsQueueInfo>> {
    // 1. Recupera i nomi dei server dal dominio.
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

    let mut all_queues: Vec<JmsQueueInfo> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    // 2. Per ogni server, ottieni i JMS server.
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
        tracing::info!("[weblogic-monitor] trying JMSServers endpoint: {}", jms_servers_url);

        let jms_servers_response = match weblogic_get(&host, &user, &password, &jms_servers_path).await {
            Ok(r) => r,
            Err(e) => {
                errors.push(format!("{}: {} su JMSServers", server_name, e));
                continue;
            }
        };

        let jms_servers_status = jms_servers_response.status();
        if jms_servers_status.as_u16() == 404 {
            tracing::info!("[weblogic-monitor] server {} non ha JMSServers (HTTP 404)", server_name);
            continue;
        }
        if !jms_servers_status.is_success() {
            errors.push(format!(
                "{}: HTTP {} su JMSServers",
                server_name,
                jms_servers_status.as_u16()
            ));
            continue;
        }

        let jms_servers_body: serde_json::Value = match jms_servers_response.json().await {
            Ok(b) => b,
            Err(e) => {
                errors.push(format!("Errore parsing JMSServers per {}: {}", server_name, e));
                continue;
            }
        };

        let jms_server_refs = extract_jms_server_refs(jms_servers_body);

        if jms_server_refs.is_empty() {
            tracing::info!("[weblogic-monitor] nessun JMS server trovato per {}", server_name);
            continue;
        }

        // 3. Per ogni JMS server, ottieni le destinazioni usando l'href del link.
        for jms_server in &jms_server_refs {
            // Costruisci l'URL delle destinazioni a partire dall'href del JMS server.
            let href = jms_server.href.trim_end_matches('/');
            let destinations_url = format!("{}/destinations", href);

            tracing::info!("[weblogic-monitor] trying JMSDestinations endpoint: {}", destinations_url);

            match weblogic_get(&host, &user, &password, &destinations_url).await {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        let body: serde_json::Value = match response.json().await {
                            Ok(b) => b,
                            Err(e) => {
                                errors.push(format!("Errore parsing destinazioni per {}: {}", jms_server.name, e));
                                continue;
                            }
                        };

                        let empty_items: Vec<serde_json::Value> = vec![];
                        let items = body
                            .pointer("/items")
                            .and_then(|v| v.as_array())
                            .unwrap_or(&empty_items);

                        // Pulisco i nomi: tengo solo ciò che è a destra dell'ultima '@'.
                        let server_name_clean = server_name.rsplit('@').next().unwrap_or(server_name.as_str());
                        let jms_server_name_clean = jms_server.name.rsplit('@').next().unwrap_or(jms_server.name.as_str());
                        let server_label = jms_server_name_clean.to_string();
                        let queues = parse_jms_queues_from_items(items, &server_label, server_name_clean, &jms_server.name);
                        all_queues.extend(queues);
                    } else if status == reqwest::StatusCode::UNAUTHORIZED {
                        return Err("Credenziali non valide".to_string());
                    } else if status.as_u16() == 404 {
                        // Nessuna destinazione per questo JMS server.
                        continue;
                    } else {
                        errors.push(format!(
                            "{}/JMS server {}: HTTP {} su destinazioni",
                            server_name,
                            jms_server.name,
                            status.as_u16()
                        ));
                    }
                }
                Err(e) => {
                    errors.push(format!(
                        "{}/JMS server {}: {} su destinazioni",
                        server_name,
                        jms_server.name,
                        e
                    ));
                }
            }
        }
    }

    if all_queues.is_empty() && !errors.is_empty() {
        return Err(format!(
            "Impossibile ottenere le code JMS: {}",
            errors.join(", ")
        ));
    }

    Ok(all_queues)
}

/// Retrieve the list of unconsumed messages for a specific JMS queue.
/// Uses the getJMSMessages operation exposed by WebLogic REST.
#[command]
pub async fn get_jms_messages(
    host: String,
    user: String,
    password: String,
    queue_name: String,
    full_name: String,
    physical_server: String,
    jms_server: String,
) -> CommandResult<Vec<JmsMessageInfo>> {
    // Percorso gerarchico per getJMSMessages.
    let get_messages_path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/getJMSMessages",
        physical_server, jms_server, full_name
    );

    tracing::info!("[weblogic-monitor] get_jms_messages: {}", get_messages_path);

    let response = weblogic_post(
        &host,
        &user,
        &password,
        &get_messages_path,
        Some(serde_json::json!({
            "selector": "",
            "max": 10000,
            "sortOn": [],
            "ascending": [true]
        })),
    )
    .await?;

    if !response.status().is_success() {
        return Err(format!(
            "Impossibile ottenere messaggi per coda {}: HTTP {}",
            queue_name,
            response.status().as_u16()
        ));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Errore parsing messaggi coda {}: {}", queue_name, e))?;

    // La risposta contiene un oggetto "return" con campo "jmsMessages" array.
    let message_ids = body
        .pointer("/return/jmsMessages")
        .and_then(|v| v.as_array())
        .or_else(|| body.pointer("/return").and_then(|v| v.as_array()))
        .or_else(|| body.pointer("/items").and_then(|v| v.as_array()))
        .ok_or_else(|| "Risposta getJMSMessages non contiene elenco messaggi".to_string())?;

    let mut messages: Vec<JmsMessageInfo> = Vec::new();

    for id_value in message_ids {
        let jms_message_id = id_value
            .as_str()
            .or_else(|| id_value.pointer("/header/jmsMessageID").and_then(|v| v.as_str()))
            .or_else(|| id_value.pointer("/JMSMessageID").and_then(|v| v.as_str()))
            .unwrap_or("sconosciuto")
            .to_string();

        // Estrai l'header del messaggio (oggetto JSON) se presente.
        let header = id_value
            .pointer("/header")
            .map(|v| serde_json::to_string(v).unwrap_or_else(|_| "{}".to_string()));

        // Per ogni messaggio, prova a leggere il corpo con getJmsTextMessage.
        let body_result = get_jms_text_message(
            &host,
            &user,
            &password,
            &queue_name,
            &full_name,
            &physical_server,
            &jms_server,
            &jms_message_id,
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

/// Sposta messaggi JMS da una coda a un'altra destinazione.
/// Usa l'operazione moveMessages di WebLogic REST.
#[command]
#[allow(clippy::too_many_arguments)]
pub async fn move_jms_messages(
    host: String,
    user: String,
    password: String,
    // Source queue (dove sono i messaggi ora)
    physical_server: String,
    jms_server: String,
    full_name: String,
    queue_name: String,
    // Target queue
    destination_id: String,  // destinationID per operazione moveMessages (estratto dal campo destinationID)
    // Messages to move
    message_ids: Vec<String>,
) -> CommandResult<String> {
    // Validazione input
    if message_ids.is_empty() {
        return Err("Almeno un messaggio deve essere selezionato".to_string());
    }
    if destination_id.trim().is_empty() {
        return Err("Destinazione target obbligatoria".to_string());
    }

    // Percorso per moveMessages (operazione WebLogic per spostare messaggi)
    // Firma: moveMessages(selector: string, destinationID: string, timeout: int)
    let move_path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/moveMessages",
        physical_server, jms_server, full_name
    );

    // Costruisce selettore JMS per i message IDs: JMSMessageID IN ('ID1', 'ID2', ...)
    let selector = message_ids
        .iter()
        .map(|id| format!("'{}'", id.replace("'", "''")))
        .collect::<Vec<_>>()
        .join(", ");
    let selector = format!("JMSMessageID IN ({})", selector);

    let timeout = 30000; // 30 secondi

    tracing::info!("[weblogic-monitor] move_jms_messages: {} -> {} ({} messaggi)", queue_name, destination_id, message_ids.len());
    tracing::debug!("[weblogic-monitor] POST {} selector={} destinationID={} timeout={}", move_path, selector, destination_id, timeout);

    let response = weblogic_post(
        &host,
        &user,
        &password,
        &move_path,
        Some(serde_json::json!({
            "selector": selector,
            "destinationID": destination_id,
            "timeout": timeout
        })),
    )
    .await?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let error_body = response.text().await.unwrap_or_default();
        tracing::error!("[weblogic-monitor] moveMessages failed HTTP {}: {}", status, error_body);
        return Err(format!(
            "Impossibile spostare messaggi da {} a {}: HTTP {} - {}",
            queue_name, destination_id, status, error_body
        ));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Errore parsing risposta moveMessages: {}", e))?;

    tracing::info!("[weblogic-monitor] moveMessages success: {:?}", body);
    Ok("ok".to_string())
}

/// Read the text body of a single JMS message via getJmsTextMessage operation.
/// server_name è nel formato "server/jms_server".
#[allow(clippy::too_many_arguments)]
async fn get_jms_text_message(
    host: &str,
    user: &str,
    password: &str,
    _queue_name: &str,
    full_name: &str,
    physical_server: &str,
    jms_server: &str,
    jms_message_id: &str,
) -> CommandResult<String> {
    let path = format!(
        "/management/weblogic/latest/domainRuntime/serverRuntimes/{}/JMSRuntime/JMSServers/{}/destinations/{}/getJMSTextMessage",
        physical_server, jms_server, full_name
    );

    let response = weblogic_post(
        host,
        user,
        password,
        &path,
        Some(serde_json::json!({
            "messageID": jms_message_id
        })),
    )
    .await?;

    if !response.status().is_success() {
        return Err(format!(
            "getJmsTextMessage HTTP {} per messaggio {}",
            response.status().as_u16(),
            jms_message_id
        ));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Errore parsing corpo messaggio: {}", e))?;

    // Il corpo testuale è sotto "return.text".
    body.pointer("/return/text")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "getJMSTextMessage non ha restituito un corpo testuale".to_string())
}

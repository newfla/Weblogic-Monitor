// Comprehensive integration tests for all Tauri commands
// Tests verify behavior without requiring a real WebLogic server
// by testing input validation and error handling paths.

use weblogic_monitor::commands::{
    get_bridges, get_jms_messages, get_jms_queues, get_servers, login, move_jms_messages,
};

// Tests for commands that have explicit input validation
#[tokio::test]
async fn test_move_jms_messages_empty_message_ids() {
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "jms.module.Queue2".to_string(),
        vec![], // empty
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.to_lowercase().contains("at least one message"));
}

#[tokio::test]
async fn test_move_jms_messages_empty_destination_id() {
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "".to_string(), // empty destination_id
        vec!["ID:123".to_string()],
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err
        .to_lowercase()
        .contains("target destination is required"));
}

#[tokio::test]
async fn test_move_jms_messages_whitespace_destination_id() {
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "   ".to_string(), // whitespace only
        vec!["ID:123".to_string()],
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err
        .to_lowercase()
        .contains("target destination is required"));
}

// Tests for commands that attempt HTTP connection (no input validation for empty strings)
// These verify the functions attempt connection and return appropriate connection errors

#[tokio::test]
async fn test_login_empty_host_attempts_connection() {
    let result = login(
        "".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    // Empty host leads to DNS error or connection failure
    assert!(
        err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("dns")
    );
}

#[tokio::test]
async fn test_login_with_invalid_host_attempts_connection() {
    let result = login(
        "invalid-host-that-does-not-exist:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    // Invalid host leads to DNS error or connection failure
    assert!(
        err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("dns")
    );
}

#[tokio::test]
async fn test_get_servers_with_invalid_host() {
    let result = get_servers(
        "invalid-host-that-does-not-exist:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("failed to get")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("dns")
    );
}

#[tokio::test]
async fn test_get_bridges_with_invalid_host() {
    let result = get_bridges(
        "invalid-host-that-does-not-exist:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("failed to get")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("dns")
    );
}

#[tokio::test]
async fn test_get_jms_queues_with_invalid_host() {
    let result = get_jms_queues(
        "invalid-host-that-does-not-exist:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("failed to get")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("dns")
    );
}

#[tokio::test]
async fn test_get_jms_messages_with_invalid_host() {
    let result = get_jms_messages(
        "invalid-host-that-does-not-exist:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("failed to get messages")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("dns")
    );
}

#[tokio::test]
async fn test_move_jms_messages_with_invalid_host() {
    let result = move_jms_messages(
        "invalid-host-that-does-not-exist:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "jms.module.Queue2".to_string(),
        vec!["ID:123".to_string()],
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("failed to move messages")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("dns")
    );
}

// Test that commands return proper error for unreachable server (connection refused)
#[tokio::test]
async fn test_login_connection_refused() {
    let result = login(
        "localhost:7001".to_string(), // assuming no server running on 7001
        "weblogic".to_string(),
        "password".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    // Connection refused or unable to reach
    assert!(
        err.to_lowercase().contains("unable to reach")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("connection refused")
    );
}

#[tokio::test]
async fn test_get_servers_connection_refused() {
    let result = get_servers(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
    )
    .await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.to_lowercase().contains("failed to get")
            || err.to_lowercase().contains("failed to connect")
            || err.to_lowercase().contains("connection refused")
    );
}

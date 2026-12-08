// Integration tests for move_jms_messages command
// These tests verify the command behavior without requiring a real WebLogic server
// by testing input validation and error handling paths.

use weblogic_monitor::commands::move_jms_messages;

#[tokio::test]
async fn test_move_jms_messages_validation_only() {
    // Test that input validation works without a real server
    // Note: tests requiring real HTTP connection are skipped
    // because we don't have a mock WebLogic server.
    // Here we only test client-side validation (empty message_ids, empty target).
    
    // Test 1: empty message_ids
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "jms.module.Queue2".to_string(),
        vec![],  // empty
    ).await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.to_lowercase().contains("at least one message"));
    
    // Test 2: empty target_destination
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "".to_string(),  // empty target
        vec!["ID:123".to_string()],
    ).await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.to_lowercase().contains("target destination is required"));
    
    // Test 3: target_destination only whitespace
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "   ".to_string(),  // whitespace only
        vec!["ID:123".to_string()],
    ).await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.to_lowercase().contains("target destination is required"));
}

#[tokio::test]
async fn test_move_jms_messages_empty_message_ids() {
    // Test that empty message_ids returns validation error
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "jms.module.Queue2".to_string(),
        vec![],  // empty
    ).await;
    assert!(result.is_err(), "Expected error but got: {:?}", result);
    let err = result.unwrap_err();
    eprintln!("Actual error: {}", err);
    assert!(err.to_lowercase().contains("at least one message"), "Error '{}' doesn't contain 'at least one message'", err);
}

#[tokio::test]
async fn test_move_jms_messages_empty_target_destination() {
    // Test that empty target_destination returns validation error
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "".to_string(),  // empty target
        vec!["ID:123".to_string()],
    ).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().to_lowercase().contains("target destination is required"));
}

#[tokio::test]
async fn test_move_jms_messages_whitespace_target_destination() {
    // Test that whitespace-only target_destination returns validation error
    let result = move_jms_messages(
        "localhost:7001".to_string(),
        "weblogic".to_string(),
        "password".to_string(),
        "AdminServer".to_string(),
        "JMSServer1".to_string(),
        "MyQueue".to_string(),
        "MyQueue".to_string(),
        "   ".to_string(),  // whitespace only
        vec!["ID:123".to_string()],
    ).await;
    assert!(result.is_err());
    assert!(result.unwrap_err().to_lowercase().contains("target destination is required"));
}
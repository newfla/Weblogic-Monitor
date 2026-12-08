// Integration tests for move_jms_messages command
// These tests verify the command behavior without requiring a real WebLogic server
// by testing input validation and error handling paths.

use weblogic_monitor::commands::move_jms_messages;

#[tokio::test]
async fn test_move_jms_messages_validation_only() {
    // Test che validazione input funziona senza server reale
    // Nota: i test che richiedono connessione HTTP reale sono saltati
    // perché non abbiamo un mock server WebLogic.
    // Qui testiamo solo la validazione lato client (message_ids vuoto, target vuoto).
    
    // Test 1: message_ids vuoto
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
    assert!(err.to_lowercase().contains("almeno un messaggio"));
    
    // Test 2: target_destination vuoto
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
    assert!(err.to_lowercase().contains("destinazione target obbligatoria"));
    
    // Test 3: target_destination solo spazi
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
    assert!(err.to_lowercase().contains("destinazione target obbligatoria"));
}

#[tokio::test]
async fn test_move_jms_messages_empty_message_ids() {
    // Test che lista vuota di message_ids ritorna errore validazione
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
    assert!(err.to_lowercase().contains("almeno un messaggio"), "Error '{}' doesn't contain 'almeno un messaggio'", err);
}

#[tokio::test]
async fn test_move_jms_messages_empty_target_destination() {
    // Test che target_destination vuoto ritorna errore validazione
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
    assert!(result.unwrap_err().contains("Destinazione target obbligatoria"));
}

#[tokio::test]
async fn test_move_jms_messages_whitespace_target_destination() {
    // Test che target_destination con soli spazi ritorna errore validazione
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
    assert!(result.unwrap_err().contains("Destinazione target obbligatoria"));
}
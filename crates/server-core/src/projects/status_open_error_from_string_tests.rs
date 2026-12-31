// codechi:test zut
use super::StatusOpenError;

#[test]
fn string_errors_keep_the_message_and_are_not_busy() {
    for message in ["server shutting down", "database is locked", ""] {
        let error = StatusOpenError::from(message.to_owned());
        assert_eq!(error.message, message);
        assert!(!error.busy, "{message:?}");
    }
}

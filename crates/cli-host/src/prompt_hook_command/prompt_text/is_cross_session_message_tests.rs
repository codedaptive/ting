// codechi:test zut
use super::is_cross_session_message::is_cross_session_message;

const MESSAGE: &str = "<cross-session-message from=\"local_5f0c2a1e\" name=\"trace-auth\">\nTraced how AuthService.login calls TokenStore.save.\n</cross-session-message>";

#[test]
fn zut_complete_cross_session_envelopes_are_detected() {
    assert!(is_cross_session_message(MESSAGE));
    assert!(is_cross_session_message(&format!(" \n{MESSAGE}\n")));
    assert!(is_cross_session_message("<cross-session-message>trace AuthService login flow</cross-session-message>"));
}

#[test]
fn zut_mentioning_cross_session_message_does_not_suppress_question() {
    assert!(!is_cross_session_message(&format!("Why does {MESSAGE} trigger the hook?")));
    assert!(!is_cross_session_message(&format!("{MESSAGE} Explain this.")));
    assert!(!is_cross_session_message("<cross-session-messages>trace AuthService</cross-session-messages>"));
    assert!(!is_cross_session_message("<cross-session-message from=\"x\">trace AuthService"));
    assert!(!is_cross_session_message("trace AuthService login"));
}

#[test]
fn zut_cross_session_message_accepts_javascript_bom_whitespace() {
    assert!(is_cross_session_message("\u{feff}<cross-session-message\u{feff}from=\"x\">done</cross-session-message>\u{feff}"));
}

// codechi:test zut
use super::is_agent_message::is_agent_message;

const HAND_BACK: &str = "<agent-message from=\"a1b2c3\">\n[Subagent hand-back] Traced how AuthService.login calls TokenStore.save and which callers are affected.\n</agent-message>";

#[test]
fn zut_complete_hand_back_envelopes_are_detected() {
    assert!(is_agent_message(HAND_BACK));
    assert!(is_agent_message(&format!(" \n{HAND_BACK}\n")));
    assert!(is_agent_message("<agent-message>trace AuthService login flow</agent-message>"));
}

#[test]
fn zut_mentioning_hand_back_does_not_suppress_question() {
    assert!(!is_agent_message(&format!("Why does {HAND_BACK} trigger the hook?")));
    assert!(!is_agent_message(&format!("{HAND_BACK} Explain this.")));
    assert!(!is_agent_message("<agent-messages>trace AuthService</agent-messages>"));
    assert!(!is_agent_message("<agent-message from=\"x\">trace AuthService"));
    assert!(!is_agent_message("trace AuthService login"));
}

#[test]
fn zut_agent_message_accepts_javascript_bom_whitespace() {
    assert!(is_agent_message("\u{feff}<agent-message\u{feff}from=\"x\">done</agent-message>\u{feff}"));
}

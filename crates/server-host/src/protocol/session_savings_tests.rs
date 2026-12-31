// codechi:test zut
use super::Session;
use ::server_core::protocol::ToolRegistry;
use std::sync::Arc;

#[test]
fn only_the_peer_supplies_the_key_and_switch_and_shares_credit_across_calls() {
    let env = |name: &str| matches!(name, "CODETEAM_SESSION" | "CCTING_TOKENS_SAVED").then(|| "1".into());
    let other = Session::new(None, &[], ToolRegistry::new());
    for (key, switch, line) in [("", None, false), ("", Some("1"), true), ("team", Some("0"), true)] {
        let session = Session::shared(None, &[], other.engine.clone())
            .with_savings_peer(Some(key.into()), switch.map(String::from));
        let savings = session.savings(&env);
        assert_eq!(savings.session, key);
        assert_eq!(savings.line, line);
        assert!(Arc::ptr_eq(&savings.memory, &session.savings(&env).memory));
        assert!(!Arc::ptr_eq(&savings.memory, &other.credited));
    }
}

#[test]
fn only_repeated_warnings_are_suppressed() {
    let last = std::sync::Mutex::new(None);
    let mut out = Vec::new();
    for warning in ["bad key\n", "bad key\n", "bad value\n"] {
        super::session_savings::warn_once(&last, warning.as_bytes(), &mut out);
    }
    assert_eq!(out, b"bad key\nbad value\n");
}

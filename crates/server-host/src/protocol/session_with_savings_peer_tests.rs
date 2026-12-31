// codechi:test zut
use super::Session;
use ::server_core::protocol::ToolRegistry;

#[test]
fn keeps_the_peer_switch_and_defaults_a_missing_key_to_empty() {
    for (key, switch, expected) in [(None, None, ""), (Some("team"), Some("0"), "team")] {
        let session = Session::new(None, &[], ToolRegistry::new())
            .with_savings_peer(key.map(String::from), switch.map(String::from));
        assert_eq!(session.savings_session, expected);
        assert_eq!(session.savings_tokens_env.as_deref(), switch);
    }
}

// codechi:test zut
use super::BotVerb;
use serde_json::json;

#[test]
fn verbs_compare_by_their_contents() {
    let call = |tool: &str| BotVerb::Call {
        tool: tool.to_string(),
        arguments: json!({}),
    };
    assert_eq!(call("explore"), call("explore"));
    assert_ne!(call("explore"), call("node"));
    assert_ne!(BotVerb::Ping, BotVerb::List);
    assert_eq!(BotVerb::Rpc { frame: None }, BotVerb::Rpc { frame: None });
}

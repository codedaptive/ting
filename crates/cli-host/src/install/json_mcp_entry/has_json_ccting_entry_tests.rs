// codechi:test zut
use super::has_json_ccting_entry;
use serde_json::json;

#[test]
fn zut_only_a_ccting_key_under_mcp_servers_counts() {
    assert!(has_json_ccting_entry(&json!({"mcpServers": {"ccting": {"command": "/x"}}})));
    assert!(has_json_ccting_entry(&json!({"mcpServers": {"other": {}, "ccting": {}}})));
    assert!(!has_json_ccting_entry(&json!({})));
    assert!(!has_json_ccting_entry(&json!({"mcpServers": {"other": {"command": "ccting"}}})));
    assert!(!has_json_ccting_entry(&json!({"ccting": {"command": "/x"}})));
    assert!(!has_json_ccting_entry(&json!({"mcp": {"ccting": {}}})));
}

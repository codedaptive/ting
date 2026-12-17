// codechi:test zit
use super::{add_json_mcp_entry::add_json_mcp_entry, has_json_ccting_entry::has_json_ccting_entry};
use serde_json::json;

#[test]
fn zut_add_creates_entry_and_preserves_other_keys() {
    let mut config = json!({"first": 1, "mcpServers": {"other": {"command": "other"}}, "last": 2});
    let keys: Vec<_> = config.as_object().unwrap().keys().cloned().collect();
    add_json_mcp_entry(&mut config, "/bin/ccting");
    assert_eq!(config["mcpServers"]["ccting"], json!({"command":"/bin/ccting", "args":["serve", "--mcp"]}));
    assert_eq!(config["mcpServers"]["other"], json!({"command":"other"}));
    assert_eq!(config["first"], 1);
    assert_eq!(config["last"], 2);
    assert_eq!(config.as_object().unwrap().keys().cloned().collect::<Vec<_>>(), keys);
    assert!(has_json_ccting_entry(&config));
    let mut empty = json!({});
    add_json_mcp_entry(&mut empty, shared::PROGRAM_NAME);
    assert_eq!(empty["mcpServers"]["ccting"]["command"], shared::PROGRAM_NAME);
}

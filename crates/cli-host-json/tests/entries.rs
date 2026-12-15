use cli_host_json::{add_json_http_entry, add_json_mcp_entry, NAME};
use serde_json::json;

#[test]
fn replacing_a_connection_preserves_neighbors_and_header_order() {
    let mut config = json!({"other": 1});
    add_json_mcp_entry(&mut config, "/tool");
    assert_eq!(config["mcpServers"][NAME], json!({"command": "/tool", "args": ["serve", "--mcp"]}));
    assert_eq!(config.as_object().unwrap().keys().collect::<Vec<_>>(), ["other", "mcpServers"]);
    config["mcpServers"]["peer"] = json!({"enabled": true});
    add_json_http_entry(&mut config, "http://localhost", &[("z", "first"), ("a", "second")]);
    assert_eq!(config["mcpServers"][NAME].to_string(),
        r#"{"type":"http","url":"http://localhost","headers":{"z":"first","a":"second"}}"#);
    add_json_mcp_entry(&mut config, "/new");
    assert_eq!(config["mcpServers"][NAME], json!({"command": "/new", "args": ["serve", "--mcp"]}));
    assert_eq!(config["mcpServers"]["peer"], json!({"enabled": true}));
    assert_eq!(config["other"], 1);
}

#[test]
fn invalid_containers_are_left_intact() {
    for before in [json!(null), json!([]), json!({"mcpServers": 1})] {
        let mut config = before.clone();
        add_json_mcp_entry(&mut config, "/tool");
        assert_eq!(config, before);
        add_json_http_entry(&mut config, "http://localhost", &[]);
        assert_eq!(config, before);
    }
    let mut empty = json!({});
    add_json_http_entry(&mut empty, "url", &[]);
    assert_eq!(empty["mcpServers"][NAME], json!({"type": "http", "url": "url", "headers": {}}));
}

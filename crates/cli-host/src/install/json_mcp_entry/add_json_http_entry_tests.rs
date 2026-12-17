// codechi:test zit
use super::{add_json_http_entry::add_json_http_entry, name::NAME};
use serde_json::{json, Value};

fn keys(value: &Value) -> Vec<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

#[test]
fn zut_add_http_sets_type_url_and_ordered_headers_and_keeps_other_keys() {
    let headers = [("Ccting-Tools", "t"), ("Ccting-Launch-Dir", "d")];
    let rows = [
        (json!({"first": 1, "mcpServers": {"other": {"command": "other"}}, "last": 2}), vec!["first", "mcpServers", "last"]),
        (json!({"first": 1}), vec!["first", "mcpServers"]),
    ];
    for (mut config, top) in rows {
        add_json_http_entry(&mut config, "http://127.0.0.1:4242/mcp", &headers);
        let entry = &config["mcpServers"][NAME];
        assert_eq!(entry, &json!({"type": "http", "url": "http://127.0.0.1:4242/mcp", "headers": {"Ccting-Tools": "t", "Ccting-Launch-Dir": "d"}}));
        assert_eq!(keys(entry), ["type", "url", "headers"]);
        assert_eq!(keys(&entry["headers"]), ["Ccting-Tools", "Ccting-Launch-Dir"]);
        assert_eq!(keys(&config), top);
        assert_eq!(config["first"], 1);
    }
}

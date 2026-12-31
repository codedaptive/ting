// codechi:test zit
use super::{has_json_ccting_entry::has_json_ccting_entry, name::NAME, remove_json_mcp_entry::remove_json_mcp_entry};
use crate::install::mcp_wiring::McpWiring;
use serde_json::{json, Value};

fn stdio(command: &str) -> McpWiring {
    McpWiring::Stdio { command: command.into() }
}

fn http(url: &str) -> McpWiring {
    McpWiring::Http { url: url.into() }
}

#[test]
fn zut_remove_only_our_command_or_url() {
    let stdio_entry = json!({"command": "/ours"});
    let http_entry = json!({"type": "http", "url": "http://127.0.0.1:4242/mcp", "headers": {}});
    let rows: [(&str, Value, McpWiring, bool); 6] = [
        ("our command", stdio_entry.clone(), stdio("/ours"), true),
        ("foreign command", stdio_entry.clone(), stdio("/foreign"), false),
        ("our url", http_entry.clone(), http("http://127.0.0.1:4242/mcp"), true),
        ("foreign url", http_entry.clone(), http("http://127.0.0.1:9999/mcp"), false),
        ("stdio entry, http wiring", stdio_entry, http("/ours"), false),
        ("http entry, stdio wiring", http_entry, stdio("http://127.0.0.1:4242/mcp"), false),
    ];
    for (case, entry, ours, removed) in rows {
        let mut config = json!({"mcpServers": {NAME: entry, "other": {}}});
        assert_eq!(remove_json_mcp_entry(&mut config, &ours), removed, "{case}");
        assert_eq!(has_json_ccting_entry(&config), !removed, "{case}");
        assert_eq!(config["mcpServers"]["other"], json!({}), "{case}");
        assert!(!remove_json_mcp_entry(&mut json!({}), &ours), "{case}");
    }
}

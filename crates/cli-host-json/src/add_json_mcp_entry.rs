//! `add_json_mcp_entry`: set the `ccting` entry in a JSON config.

use super::name::NAME;
use super::servers::SERVERS;
use serde_json::{json, Value};

/// Sets `mcpServers.ccting` to run `command serve --mcp`, adding `mcpServers` at the end when missing. The
/// caller checks that `config` is an object whose `mcpServers`, when present, is an object.
pub fn add_json_mcp_entry(config: &mut Value, command: &str) {
    let Some(object) = config.as_object_mut() else { return };
    let servers = object.entry(SERVERS).or_insert_with(|| json!({}));
    if let Some(servers) = servers.as_object_mut() {
        servers.insert(NAME.to_owned(), json!({"command": command, "args": ["serve", "--mcp"]}));
    }
}

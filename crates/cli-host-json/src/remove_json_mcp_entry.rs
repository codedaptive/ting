//! `remove_json_mcp_entry`: take our `ccting` entry out of a JSON config.

use super::name::NAME;
use super::servers::SERVERS;
use cli_host_manifest::McpWiring;
use serde_json::Value;

/// Removes `mcpServers.ccting` when it is `ours`: its `command` is the `Stdio` command, or its `url` the `Http`
/// url. True when it did.
pub fn remove_json_mcp_entry(config: &mut Value, ours: &McpWiring) -> bool {
    let (key, value) = match ours {
        McpWiring::Stdio { command } => ("command", command),
        McpWiring::Http { url } => ("url", url),
    };
    let Some(servers) = config.get_mut(SERVERS).and_then(Value::as_object_mut) else { return false };
    if servers.get(NAME).and_then(|entry| entry.get(key)).and_then(Value::as_str) != Some(value.as_str()) {
        return false;
    }
    servers.shift_remove(NAME).is_some()
}

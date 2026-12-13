//! `McpWiring::of_item`: the wiring a recorded MCP item names.

use super::manifest_item::ManifestItem;
use super::mcp_wiring::McpWiring;

impl McpWiring {
    /// The wiring a recorded MCP item names: `Http` when it has a url, else `Stdio` with its command (empty when it
    /// has none, which matches no entry install writes).
    pub fn of_item(item: &ManifestItem) -> McpWiring {
        match &item.url {
            Some(url) => McpWiring::Http { url: url.clone() },
            None => McpWiring::Stdio { command: item.command.clone().unwrap_or_default() },
        }
    }
}

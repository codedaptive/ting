//! `ManifestItem::wiring`: the wiring a recorded MCP item names.

use super::manifest_item::ManifestItem;
use cli_install_data::McpWiring;

impl ManifestItem {
    /// The wiring a recorded MCP item names: `Http` when it has a url, else `Stdio` with its command (empty when it
    /// has none, which matches no entry install writes).
    pub fn wiring(&self) -> McpWiring {
        match &self.url {
            Some(url) => McpWiring::Http { url: url.clone() },
            None => McpWiring::Stdio { command: self.command.clone().unwrap_or_default() },
        }
    }
}

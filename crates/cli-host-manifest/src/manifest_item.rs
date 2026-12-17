//! `ManifestItem`: one thing install placed.

use cli_host_harness::Harness;
use super::item_kind::ItemKind;
use std::path::PathBuf;

/// `path` is what was placed (for `Mcp`, the config file, empty for Grok). `target` is a link's target; `harness` names an MCP
/// entry's harness, `command` a stdio entry's or a login service's command (the binary it runs) and `url` an HTTP
/// entry's URL;
/// `created_file` is true when install created that config file, and `created_servers` when install added the JSON
/// config's `mcpServers` key. `digest` is the `content_digest` of a placed skill, binary or login service file, what tells that file
/// from one changed since install.
#[derive(Clone, Debug, PartialEq)]
pub struct ManifestItem {
    pub kind: ItemKind,
    pub path: PathBuf,
    pub target: Option<PathBuf>,
    pub harness: Option<Harness>,
    pub command: Option<String>,
    pub url: Option<String>,
    pub created_file: bool,
    pub created_servers: bool,
    pub digest: Option<String>,
}

impl ManifestItem {
    /// Only Grok's user MCP entry is owned by name and scope instead of a file path.
    pub fn is_grok_mcp(&self) -> bool {
        self.kind == ItemKind::Mcp && self.harness == Some(Harness::Grok)
    }
}

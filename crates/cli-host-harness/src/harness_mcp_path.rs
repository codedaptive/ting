//! `Harness::mcp_path`: the config file that holds a harness's MCP servers.

use super::harness::Harness;
use super::install_location::InstallLocation;
use std::path::{Path, PathBuf};

impl Harness {
    /// Return the config file for a file-based harness. Grok manages its own config through its CLI.
    pub fn mcp_path(self, home: &Path, cwd: &Path, location: InstallLocation) -> Option<PathBuf> {
        Some(match (self, location) {
            (Harness::Grok, _) => return None,
            (Harness::Claude, InstallLocation::Local) => cwd.join(".mcp.json"),
            (Harness::Claude, InstallLocation::Global) => home.join(".claude.json"),
            (Harness::Codex, _) => home.join(".codex/config.toml"),
            (Harness::Cursor, _) => home.join(".cursor/mcp.json"),
        })
    }
}

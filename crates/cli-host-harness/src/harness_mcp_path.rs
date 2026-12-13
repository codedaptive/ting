//! `Harness::mcp_path`: the config file that holds a harness's MCP servers.

use super::harness::Harness;
use super::install_location::InstallLocation;
use std::path::{Path, PathBuf};

impl Harness {
    /// Claude: `~/.claude.json` (the project's `.mcp.json` with `--location local`); Codex: `~/.codex/config.toml`
    /// (the only TOML one); Cursor: `~/.cursor/mcp.json`.
    pub fn mcp_path(self, home: &Path, cwd: &Path, location: InstallLocation) -> PathBuf {
        match (self, location) {
            (Harness::Claude, InstallLocation::Local) => cwd.join(".mcp.json"),
            (Harness::Claude, InstallLocation::Global) => home.join(".claude.json"),
            (Harness::Codex, _) => home.join(".codex/config.toml"),
            (Harness::Cursor, _) => home.join(".cursor/mcp.json"),
        }
    }
}

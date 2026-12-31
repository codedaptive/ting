use super::{harness::Harness, install_location::InstallLocation};
use std::path::{Path, PathBuf};

impl Harness {
    pub fn mcp_path(self, home: &Path, cwd: &Path, location: InstallLocation) -> PathBuf {
        match (self, location) {
            (Harness::Claude, InstallLocation::Local) => cwd.join(".mcp.json"),
            (Harness::Claude, InstallLocation::Global) => home.join(".claude.json"),
            (Harness::Codex, _) => home.join(".codex/config.toml"),
            (Harness::Grok, _) => home.join(".grok/config.toml"),
        }
    }
}

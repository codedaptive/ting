use super::{harness::Harness, install_location::InstallLocation};
use std::path::{Path, PathBuf};

impl Harness {
    pub fn skill_path(self, home: &Path, cwd: &Path, location: InstallLocation) -> PathBuf {
        let root = match (self, location) {
            (Harness::Claude, InstallLocation::Local) => cwd.join(".claude"),
            (Harness::Claude, InstallLocation::Global) => home.join(".claude"),
            (Harness::Codex, _) => home.join(".agents"),
            (Harness::Grok, _) => home.join(".grok"),
        };
        root.join("skills/ccting/SKILL.md")
    }
}

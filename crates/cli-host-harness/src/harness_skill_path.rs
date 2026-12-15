//! `Harness::skill_path`: where install writes Ting's skill file for a harness.

use super::harness::Harness;
use super::install_location::InstallLocation;
use std::path::{Path, PathBuf};

impl Harness {
    /// mootx01's host map: Claude reads `~/.claude/skills` (the project's `.claude/skills` with
    /// `--location local`), Codex `~/.agents/skills`, Grok Build `~/.grok/skills`.
    pub fn skill_path(self, home: &Path, cwd: &Path, location: InstallLocation) -> PathBuf {
        let root = match (self, location) {
            (Harness::Claude, InstallLocation::Local) => cwd.join(".claude"),
            (Harness::Claude, InstallLocation::Global) => home.join(".claude"),
            (Harness::Codex, _) => home.join(".agents"),
            (Harness::Grok, _) => home.join(".grok"),
            (Harness::Cursor, _) => home.join(".cursor"),
        };
        root.join("skills/ccting/SKILL.md")
    }
}

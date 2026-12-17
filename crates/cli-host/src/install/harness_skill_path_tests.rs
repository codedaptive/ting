// codechi:test zit
use super::{harness::Harness, install_location::InstallLocation};
use std::path::{Path, PathBuf};

#[test]
fn zut_skill_paths_follow_the_host_map() {
    let (home, cwd) = (Path::new("/h"), Path::new("/p"));
    let path = |harness: Harness, location| harness.skill_path(home, cwd, location);
    assert_eq!(path(Harness::Claude, InstallLocation::Global), PathBuf::from("/h/.claude/skills/ccting/SKILL.md"));
    assert_eq!(path(Harness::Claude, InstallLocation::Local), PathBuf::from("/p/.claude/skills/ccting/SKILL.md"));
    assert_eq!(path(Harness::Codex, InstallLocation::Global), PathBuf::from("/h/.agents/skills/ccting/SKILL.md"));
    assert_eq!(path(Harness::Cursor, InstallLocation::Local), PathBuf::from("/h/.cursor/skills/ccting/SKILL.md"));
}

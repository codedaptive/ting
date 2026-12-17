// codechi:test zit
use super::{harness::Harness, install_location::InstallLocation};
use std::path::{Path, PathBuf};

#[test]
fn zut_mcp_config_paths_per_harness_and_location() {
    let (home, cwd) = (Path::new("/h"), Path::new("/p"));
    let path = |harness: Harness, location| harness.mcp_path(home, cwd, location);
    assert_eq!(path(Harness::Claude, InstallLocation::Global), PathBuf::from("/h/.claude.json"));
    assert_eq!(path(Harness::Claude, InstallLocation::Local), PathBuf::from("/p/.mcp.json"));
    assert_eq!(path(Harness::Codex, InstallLocation::Global), PathBuf::from("/h/.codex/config.toml"));
    assert_eq!(path(Harness::Cursor, InstallLocation::Local), PathBuf::from("/h/.cursor/mcp.json"));
}

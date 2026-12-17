use cli_host_harness::{Harness, InstallLocation};
use std::path::{Path, PathBuf};

#[test]
fn zut_mcp_config_paths_per_harness_and_location() {
    let (home, cwd) = (Path::new("/h"), Path::new("/p"));
    let path = |harness: Harness, location| harness.mcp_path(home, cwd, location);
    assert_eq!(path(Harness::Claude, InstallLocation::Global), Some(PathBuf::from("/h/.claude.json")));
    assert_eq!(path(Harness::Claude, InstallLocation::Local), Some(PathBuf::from("/p/.mcp.json")));
    assert_eq!(path(Harness::Codex, InstallLocation::Global), Some(PathBuf::from("/h/.codex/config.toml")));
    assert_eq!(path(Harness::Grok, InstallLocation::Global), None);
    assert_eq!(path(Harness::Cursor, InstallLocation::Local), Some(PathBuf::from("/h/.cursor/mcp.json")));
}

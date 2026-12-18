// codechi:test zut
use super::folder_database_path::folder_database_path;
use std::path::{Path, PathBuf};

#[test]
fn folder_database_path_uses_the_requested_folder_or_server_default() {
    let root = Path::new("/r");
    let server_dir = std::env::var("CCTING_DIR")
        .ok()
        .map(|dir| dir.trim().to_string())
        .filter(|dir| !dir.is_empty())
        .unwrap_or_else(|| ".ccting".to_string());
    let server = PathBuf::from(format!("/r/{server_dir}/ccting.db"));
    for (folder, expected) in [
        (Some("cg-alt"), Path::new("/r/cg-alt/ccting.db")),
        (Some("other"), Path::new("/r/other/ccting.db")),
        (None, server.as_path()),
        (Some(""), server.as_path()),
        (Some("   "), server.as_path()),
    ] {
        assert_eq!(folder_database_path(root, folder), expected, "{folder:?}");
    }
}

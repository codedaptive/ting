// codechi:test zut
use super::folder_database_path::folder_database_path;
use std::path::Path;

#[test]
fn folder_database_path_uses_the_requested_folder_or_server_default() {
    let root = Path::new("/r");
    let server = match std::env::var_os("CCTING_DIR") {
        None => Path::new("/r/.ccting/ccting.db").to_path_buf(),
        Some(_) => ::store::location::database_path(root),
    };
    for (folder, expected) in [
        (Some("cg-alt"), Path::new("/r/cg-alt/ccting.db")),
        (Some("other"), Path::new("/r/other/ccting.db")),
        (None, server.as_path()),
    ] {
        assert_eq!(folder_database_path(root, folder), expected, "{folder:?}");
    }
}

// codechi:test zut
use super::folder_database_path::folder_database_path;
use std::path::Path;

#[test]
fn folder_database_path_uses_the_requested_folder_or_server_default() {
    let root = Path::new("/r");
    for (folder, server_folder, expected) in [
        (Some("cg-alt"), None, "/r/cg-alt/ccting.db"),
        (Some("cg-alt"), Some("srv"), "/r/cg-alt/ccting.db"),
        (None, None, "/r/.ccting/ccting.db"),
        (None, Some("srv"), "/r/srv/ccting.db"),
        (Some(""), Some("srv"), "/r/srv/ccting.db"),
        (Some("   "), Some("srv"), "/r/srv/ccting.db"),
        (Some("   "), None, "/r/.ccting/ccting.db"),
    ] {
        assert_eq!(
            folder_database_path(root, folder, server_folder),
            Path::new(expected),
            "{folder:?} {server_folder:?}"
        );
    }
}

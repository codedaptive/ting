// codechi:test zut
//! Explicit folder names select the database path without changing the environment.

use super::database_path_in;
use std::path::Path;

#[test]
fn selects_the_requested_database_path() {
    let root = Path::new("/projects/app");
    for (folder, expected) in [
        ("idx", "/projects/app/idx/ccting.db"),
        ("../x", "/projects/app/.ccting/ccting.db"),
        ("a/b", "/projects/app/.ccting/ccting.db"),
        ("/abs", "/projects/app/.ccting/ccting.db"),
    ] {
        assert_eq!(
            database_path_in(root, Some(folder)),
            Path::new(expected),
            "{folder}"
        );
    }
    for folder in [Some(".ccting"), None] {
        assert_eq!(
            database_path_in(root, folder),
            Path::new("/projects/app/.ccting/ccting.db"),
            "{folder:?}"
        );
    }
}

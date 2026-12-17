// codechi:test zit
//! `index_dir_in`: the folder argument names the index directory under the root, and that directory is the
//! database path's parent.

use super::{database_path_in, index_dir_in};
use std::path::Path;

#[test]
fn selects_the_requested_directory() {
    let root = Path::new("/projects/app");
    for (folder, expected) in [
        (None, "/projects/app/.ccting"),
        (Some("idx"), "/projects/app/idx"),
        (Some(".ccting-wsl"), "/projects/app/.ccting-wsl"),
    ] {
        let dir = index_dir_in(root, folder);
        assert_eq!(dir, Path::new(expected), "{folder:?}");
        assert_eq!(
            Some(dir.as_path()),
            database_path_in(root, folder).parent(),
            "{folder:?}"
        );
    }
}

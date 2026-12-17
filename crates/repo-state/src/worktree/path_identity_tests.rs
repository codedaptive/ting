// codechi:test zit
//! Tests of path_identity: real directories in a temp root, so in the integration group.

use super::path_identity::path_identity;
use crate::git::temp_dir;

mod integration {
    use super::*;

    #[test]
    fn every_spelling_of_a_folder_gives_its_canonical_path() {
        let dir = temp_dir("path-identity");
        std::fs::create_dir(dir.join("a")).unwrap();
        std::fs::create_dir(dir.join("b")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.join("a"), dir.join("link")).unwrap();
        let canonical = |p: &str| {
            let real = std::fs::canonicalize(dir.join(p)).unwrap().to_string_lossy().into_owned();
            if cfg!(windows) { real.to_lowercase() } else { real }
        };
        let a = canonical("a");
        let mut rows = vec![("a", a.clone()), ("b/../a", a.clone()), ("b", canonical("b"))];
        if cfg!(unix) {
            rows.push(("link", a.clone()));
        }
        for (spelling, expected) in rows {
            assert_eq!(path_identity(&dir.join(spelling)), expected, "spelling {spelling}");
        }
        assert_ne!(path_identity(&dir.join("b")), a);
    }
}

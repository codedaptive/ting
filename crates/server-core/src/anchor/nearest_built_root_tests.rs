// codechi:test zut
use super::nearest_built_root;
use std::path::{Path, PathBuf};

#[test]
fn nearest_built_root_is_the_first_built_folder_up_from_the_path() {
    let rows: &[(&str, &[&str], Option<&str>)] = &[
        ("the path itself", &["/a/b/c"], Some("/a/b/c")),
        ("an ancestor", &["/a"], Some("/a")),
        ("the nearer of two", &["/a", "/a/b"], Some("/a/b")),
        ("the filesystem root", &["/"], Some("/")),
        ("only a sibling", &["/a/x"], None),
        ("none", &[], None),
    ];
    for (case, built, expected) in rows {
        let found = nearest_built_root(Path::new("/a/b/c"), &|dir| built.iter().any(|root| dir == Path::new(root)));
        assert_eq!(found, expected.map(PathBuf::from), "{case}");
    }
}

// codechi:test zut
#[cfg(unix)]
use std::path::Path;

#[cfg(unix)]
use crate::discover::root_relative_path;

// Unix only: the rows use "/r" as an absolute root; on Windows "/r" has no drive prefix, so is not absolute.
#[cfg(unix)]
#[test]
fn reads_each_path_form_from_the_root() {
    let rows: [(&str, &str, Option<&str>); 12] = [
        ("/r", "a.rs", Some("a.rs")),
        ("/r", "./a.rs", Some("a.rs")),
        ("/r", "sub\\a.rs", Some("sub/a.rs")),
        ("/r", "a/../b.rs", Some("b.rs")),
        ("/r", "sub//./a.rs", Some("sub/a.rs")),
        ("/r", "../x", None),
        ("/r", "a/../../x", None),
        ("/r", "", Some("")),
        ("/r", ".", Some("")),
        ("/r", "/r/src/a.rs", Some("src/a.rs")),
        ("/r", "/r", Some("")),
        ("/r", "/r/../x.rs", None),
    ];
    for (root, path, expected) in rows {
        assert_eq!(
            root_relative_path(&crate::DiskFileSource, Path::new(root), Path::new(path)).as_deref(),
            expected,
            "root {root}, path {path}"
        );
    }
}

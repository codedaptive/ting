use source_model::is_index_folder;

#[test]
fn skips_the_given_folder_and_always_the_ccting_and_codegraph_folders() {
    let rows = [
        (".ccting", ".ccting", true),
        (".ccting-wsl", ".ccting", true),
        (".ccting", ".idx", true),
        (".ccting-wsl", ".idx", true),
        (".cctingx", ".ccting", false),
        ("ccting", ".ccting", false),
        (".codegraph", ".ccting", true),
        (".codegraph-wsl", ".ccting", true),
        (".idx", ".idx", true),
        (".idx", ".ccting", false),
        (".codegraph", ".idx", true),
        ("codegraph", ".ccting", false),
        (".codegraphx", ".ccting", false),
        ("a/b", "a/b", false),
        ("a\\b", "a\\b", false),
        (".", ".", false),
        ("..", "..", false),
        ("", "", false),
    ];
    for (name, folder, expected) in rows {
        assert_eq!(
            is_index_folder(name, folder),
            expected,
            "name {name:?}, folder {folder:?}"
        );
    }
}

#[cfg(unix)]
use std::path::Path;

#[cfg(unix)]
use source_files_paths::root_relative_path;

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
            root_relative_path(Path::new(root), Path::new(path)).as_deref(),
            expected,
            "root {root}, path {path}"
        );
    }
}

#[test]
fn environment_folder() {
    let raw = std::env::var_os("CCTING_DIR");
    assert_eq!(
        source_files_paths::env_index_folder(),
        source_model::index_folder_from(raw.as_deref())
    );
}

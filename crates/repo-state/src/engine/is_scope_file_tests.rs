// codechi:test zut
use super::is_scope_file::is_scope_file;

#[test]
fn matches_only_the_final_scope_filename() {
    for (path, expected) in [
        (".gitignore", true),
        ("a/b/.gitignore", true),
        ("ccting.json", true),
        ("a/ccting.json", true),
        ("a.gitignore", false),
        ("src/x.rs", false),
    ] {
        assert_eq!(is_scope_file(path), expected, "{path}");
    }
}

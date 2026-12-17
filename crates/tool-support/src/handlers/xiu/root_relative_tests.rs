// codechi:test zut
use super::root_relative;
use std::path::Path;

#[test]
fn zut_root_relative() {
    // name, root, path, expected key
    let cases: &[(&str, &str, &str, Option<&str>)] = &[
        ("nested file", "/repo", "/repo/src/a.rs", Some("src/a.rs")),
        ("file at the root", "/repo", "/repo/a.rs", Some("a.rs")),
        ("outside the root", "/repo", "/other/a.rs", None),
        ("a sibling sharing a prefix", "/repo", "/repo2/a.rs", None),
    ];
    for &(name, root, path, expected) in cases {
        assert_eq!(
            root_relative(Path::new(root), Path::new(path)).as_deref(),
            expected,
            "{name}"
        );
    }
}

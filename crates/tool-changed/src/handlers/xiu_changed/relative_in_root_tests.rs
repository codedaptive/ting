// codechi:test zut
use super::relative_in_root;

#[test]
fn zut_relative_in_root() {
    let root = std::env::temp_dir().join("tessera-changed-no-such-root");
    let inside = root.join("src").join("a.rs");
    let at_root = root.join("a.rs");
    let outside = std::env::temp_dir()
        .join("tessera-changed-elsewhere")
        .join("a.rs");
    let sibling = std::env::temp_dir()
        .join("tessera-changed-no-such-root2")
        .join("a.rs");
    let cases: &[(&str, String, &str)] = &[
        (
            "absolute inside the folder",
            inside.display().to_string(),
            "src/a.rs",
        ),
        (
            "absolute at the folder's top",
            at_root.display().to_string(),
            "a.rs",
        ),
        (
            "relative, kept as given",
            "src/a.rs".to_string(),
            "src/a.rs",
        ),
        (
            "relative leaving the folder",
            "../x.rs".to_string(),
            "../x.rs",
        ),
        (
            "absolute outside the folder",
            outside.display().to_string(),
            &outside.display().to_string(),
        ),
        (
            "absolute sibling sharing a prefix",
            sibling.display().to_string(),
            &sibling.display().to_string(),
        ),
        (
            "the folder itself",
            root.display().to_string(),
            &root.display().to_string(),
        ),
    ];
    for (name, asked, expected) in cases {
        assert_eq!(relative_in_root(&root, asked), *expected, "{name}");
    }
}

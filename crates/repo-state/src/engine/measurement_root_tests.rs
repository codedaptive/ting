// codechi:test zut
use super::measurement_root::measurement_root;
use std::path::Path;

#[test]
fn relative_and_absolute_spellings_resolve_lexically_without_existing_paths() {
    let expected = std::env::current_dir().unwrap().join("missing-root");
    assert_eq!(
        measurement_root(Path::new("./missing/../missing-root")).unwrap(),
        expected
    );
    assert_eq!(
        measurement_root(&expected.join("child/../.")).unwrap(),
        expected
    );
    #[cfg(unix)]
    assert_eq!(
        measurement_root(Path::new("/../../missing-root")).unwrap(),
        Path::new("/missing-root")
    );
}

#[cfg(unix)]
#[test]
fn a_symlink_keeps_its_lexical_key_instead_of_the_target_key() {
    let (root, _writer) = ::index::engine::engine_test_support::built(
        "measurement-root-symlink",
        &[("a.rs", "pub fn a() {}\n")],
    );
    let link = root.join("alias");
    std::os::unix::fs::symlink(&*root, &link).unwrap();
    assert_ne!(
        measurement_root(&link).unwrap(),
        measurement_root(&root).unwrap()
    );
    assert_eq!(
        measurement_root(&link.join("..")).unwrap(),
        measurement_root(&root).unwrap()
    );
}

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

// codechi:test zit
use super::*;

#[test]
fn swift_uses_the_swiftpm_directory_and_rust_the_crate() {
    let members = cargo_members(&[("my-lib".into(), "lib".into())]);
    let swift = module_of("swift", "Sources/my-mod/a.swift", &members).unwrap();
    assert_eq!((swift.id.as_str(), swift.name.as_str()), ("my-mod", "my_mod"));
    let rust = module_of("rust", "lib/src/a.rs", &members).unwrap();
    assert_eq!((rust.id.as_str(), rust.name.as_str()), ("lib", "my_lib"));
}

#[test]
fn other_languages_and_unmatched_paths_are_unknown() {
    let members = cargo_members(&[("my-lib".into(), "lib".into())]);
    assert!(module_of("python", "lib/a.py", &members).is_none());
    assert!(module_of("rust", "Sources/A/a.rs", &members).is_none());
    assert!(module_of("swift", "lib/src/a.swift", &members).is_none());
}

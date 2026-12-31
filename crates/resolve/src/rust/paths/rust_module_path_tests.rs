// codechi:test zut
use super::rust_module_path;

#[test]
fn crate_roots_and_mod_files_do_not_add_a_module_segment() {
    assert_eq!(
        rust_module_path("crates/app/src/net/config.rs"),
        ["net", "config"]
    );
    assert_eq!(rust_module_path("src/net/mod.rs"), ["net"]);
    assert!(rust_module_path("src/lib.rs").is_empty());
    assert!(rust_module_path("src/main.rs").is_empty());
}

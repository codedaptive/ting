// codechi:test zut
use super::rust_module_name::rust_module_name;

#[test]
fn a_files_module_name() {
    assert_eq!(rust_module_name("src/glob.rs"), "glob");
    assert_eq!(rust_module_name("src/walk/mod.rs"), "walk");
    assert_eq!(rust_module_name("crates/core/lib.rs"), "core");
    assert_eq!(rust_module_name("main.rs"), "main");
}

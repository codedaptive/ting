// codechi:test zut
use super::rust_module_dir::rust_module_dir;

#[test]
fn a_files_module_subtree() {
    assert_eq!(rust_module_dir("src/net.rs"), "src/net");
    assert_eq!(rust_module_dir("src/net/mod.rs"), "src/net");
    assert_eq!(rust_module_dir("src/lib.rs"), "src");
    assert_eq!(rust_module_dir("lib.rs"), ".");
    assert_eq!(rust_module_dir("build.rs"), "build");
}

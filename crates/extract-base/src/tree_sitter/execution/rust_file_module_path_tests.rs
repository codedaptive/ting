// codechi:test zut
// Fork 4fdda779: src/extraction/tree-sitter.ts:8566-8589, __tests__/rust-crate-roots.test.ts.
use super::rust_file_module_path::rust_file_module_path;

#[test]
fn frey_sibling_file_module_path_distinguishes_roots_and_module_files() {
    for (path, expected) in [
        ("/p/src/lib.rs", vec![]), ("/p/src/main.rs", vec![]),
        ("/p/src/bin/demo.rs", vec![]), ("/p/src/a/b.rs", vec!["a", "b"]),
        ("/p/src/a/b/mod.rs", vec!["a", "b"]), ("no_src/file.rs", vec![]),
        (r"C:\p\src\a.rs", vec!["a"]),
    ] { assert_eq!(rust_file_module_path(path), expected, "{path}"); }
}

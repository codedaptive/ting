// codechi:test rit
use super::rust_lib_module::rust_lib_module;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn a_crates_library_root_its_manifest_path_first() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[workspace]\nmembers = [\"a\", \"b\"]\n");
    ctx.add_disk_file("a/Cargo.toml", "[package]\nname = \"a\"\n[lib]\npath = \"core.rs\"\n");
    ctx.add_disk_file("a/core.rs", "");
    ctx.add_disk_file("b/Cargo.toml", "[package]\nname = \"b\"\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_lib_module("a", cx).expect("lib");
    assert_eq!((m.file.as_str(), m.dir.as_str()), ("a/core.rs", "a"));
    assert_eq!(rust_lib_module("b", cx), None);
}

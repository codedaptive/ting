// codechi:test rit
use super::rust_file_module::rust_file_module;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

// fork 4fdda779 name-matcher.ts:10309-10317
#[test]
fn zut_r18_claimed_file_uses_its_parent_directory() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;");
    ctx.add_file("src/x/other.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_file_module("src/x/other.rs", cx);
    assert_eq!((m.file.as_str(), m.dir.as_str(), m.block, m.root, m.alt), ("src/x/other.rs", "src/x", None, false, None));
}

#[test]
fn a_files_module_directory() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_file_module("src/lib.rs", cx);
    assert_eq!((m.dir.as_str(), m.root, m.block), ("src", true, None));
    assert_eq!(rust_file_module("src/sync/mod.rs", cx).dir, "src/sync");
    let m = rust_file_module("src/sync.rs", cx);
    assert_eq!((m.dir.as_str(), m.root), ("src/sync", false));
}

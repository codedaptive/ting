// codechi:test rit
use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_module::RustModule;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

// fork 4fdda779 name-matcher.ts:10331-10341
#[test]
fn zut_r18_claims_choose_the_declaring_targets_crate_root_recursively() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "");
    ctx.add_file("tests/t.rs", "#[path = \"../src/helper_impl.rs\"] mod helper;");
    ctx.add_file("src/helper_impl.rs", "#[path = \"nested/leaf.rs\"] mod leaf;");
    ctx.add_file("src/nested/leaf.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let root = Some(RustModule { file: "tests/t.rs".into(), dir: "tests".into(), block: None, root: true, alt: None });
    assert_eq!(rust_crate_root_module("src/helper_impl.rs", cx), root);
    assert_eq!(rust_crate_root_module("src/nested/leaf.rs", cx), root);
}

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for path in ["src/lib.rs", "src/main.rs", "src/a.rs", "tests/t.rs", "tests/support/mod.rs", "src/bin/tool/main.rs", "src/bin/tool/x.rs"] {
        ctx.add_disk_file(path, "");
    }
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx
}

#[test]
fn a_source_file_is_under_the_library_root_with_main_beside_it() {
    let ctx = project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_crate_root_module("src/a.rs", cx).expect("root");
    assert_eq!((m.file.as_str(), m.dir.as_str(), m.alt.as_deref()), ("src/lib.rs", "src", Some("src/main.rs")));
    let m = rust_crate_root_module("src/main.rs", cx).expect("root");
    assert_eq!((m.file.as_str(), m.alt.as_deref()), ("src/main.rs", Some("src/lib.rs")));
}

#[test]
fn a_target_is_its_own_root_and_a_shared_test_module_has_none() {
    let ctx = project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let file = |p| rust_crate_root_module(p, cx).map(|m| m.file);
    assert_eq!(file("tests/t.rs").as_deref(), Some("tests/t.rs"));
    assert_eq!(file("src/bin/tool/x.rs").as_deref(), Some("src/bin/tool/main.rs"));
    assert_eq!(file("tests/support/mod.rs"), None);
}

/// Fork 4fdda779: an explicitly placed example is its own root even without a file on disk.
#[test]
fn rust_crate_root_module_fork_example_path() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n[[example]]\nname = \"x\"\npath = \"demos/x.rs\"\n");
    let memo = RustMemo::default();
    assert_eq!(
        rust_crate_root_module("demos/x.rs", RustCx { ctx: &ctx, memo: &memo }),
        Some(RustModule { file: "demos/x.rs".into(), dir: "demos".into(), block: None, root: true, alt: None })
    );
}

/// Fork 4fdda779: an explicitly placed test under src is its own root even beside a library.
#[test]
fn rust_crate_root_module_fork_test_path_under_src() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n[[test]]\nname = \"x\"\npath = \"src/it.rs\"\n");
    ctx.add_disk_file("src/lib.rs", "");
    let memo = RustMemo::default();
    assert_eq!(
        rust_crate_root_module("src/it.rs", RustCx { ctx: &ctx, memo: &memo }),
        Some(RustModule { file: "src/it.rs".into(), dir: "src".into(), block: None, root: true, alt: None })
    );
}

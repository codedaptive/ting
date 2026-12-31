// codechi:test rit
use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_submodule::rust_submodule;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

// fork 4fdda779 name-matcher.ts:10404-10420,10436-10438
#[test]
fn zut_r18_path_submodule_requires_one_existing_unconditional_target() {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "#[path = \"x/other.rs\"] mod foo;\n#[cfg_attr(docsrs, path = \"d.rs\")] mod de;\n#[cfg(unix)] #[path = \"unix.rs\"] mod imp;\n#[cfg(windows)] #[path = \"windows.rs\"] mod imp;\n#[path = \"absent.rs\"] mod missing;");
    for file in ["src/x/other.rs", "src/d.rs", "src/unix.rs", "src/windows.rs"] { ctx.add_file(file, ""); }
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let root = rust_crate_root_module("src/lib.rs", cx).expect("root");
    assert_eq!(rust_submodule(&root, "foo", cx, 0), Some(super::rust_module::RustModule {
        file: "src/x/other.rs".into(), dir: "src/x".into(), block: None, root: false, alt: None,
    }));
    assert_eq!(rust_submodule(&root, "de", cx, 0), None);
    assert_eq!(rust_submodule(&root, "imp", cx, 0), None);
    assert_eq!(rust_submodule(&root, "missing", cx, 0), None);
}

// fork 4fdda779 name-matcher.ts:10404-10420
#[test]
fn zut_r18_path_submodule_uses_declarations_in_its_own_block() {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "#[path = \"root.rs\"] mod item; mod outer { #[path = \"nested.rs\"] mod item; }");
    ctx.add_file("src/root.rs", "");
    ctx.add_file("src/outer/nested.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let root = rust_crate_root_module("src/lib.rs", cx).expect("root");
    let outer = rust_submodule(&root, "outer", cx, 0).expect("outer");
    assert_eq!(rust_submodule(&outer, "item", cx, 0).map(|m| m.file), Some("src/outer/nested.rs".into()));
    assert_eq!(rust_submodule(&root, "item", cx, 0).map(|m| m.file), Some("src/root.rs".into()));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_in_a_file_and_one_declared_inline() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let root = rust_crate_root_module("src/lib.rs", cx).expect("root");
    let util = rust_submodule(&root, "util", cx, 0).expect("util");
    assert_eq!((util.file.as_str(), util.dir.as_str(), util.block), ("src/util.rs", "src/util", None));
    let inner = rust_submodule(&util, "inner", cx, 0).expect("inner");
    assert_eq!((inner.file.as_str(), inner.dir.as_str(), inner.block), ("src/util.rs", "src/util/inner", Some(0)));
    assert_eq!(rust_submodule(&root, "nothing", cx, 0), None);
}

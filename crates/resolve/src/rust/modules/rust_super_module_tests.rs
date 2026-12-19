// codechi:test rit
use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_file_module::rust_file_module;
use super::rust_submodule::rust_submodule;
use super::rust_super_module::rust_super_module;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

// fork 4fdda779 name-matcher.ts:10443-10456
#[test]
fn zut_r18_claimed_file_super_is_the_declaring_file_module() {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "mod scaling;");
    ctx.add_file("src/scaling.rs", "#[cfg(test)]\n#[path = \"../tests/unit/scaling_tests.rs\"]\nmod tests;");
    ctx.add_file("tests/unit/scaling_tests.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_file_module("tests/unit/scaling_tests.rs", cx);
    assert_eq!(rust_super_module(&m, cx).map(|m| (m.file, m.block)), Some(("src/scaling.rs".into(), None)));
}

// fork 4fdda779 name-matcher.ts:10443-10456
#[test]
fn zut_r18_claimed_file_super_is_the_declaring_inline_block() {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "mod outer { #[path = \"p.rs\"] mod inner; }");
    ctx.add_file("src/outer/p.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let m = rust_file_module("src/outer/p.rs", cx);
    assert_eq!(rust_super_module(&m, cx).map(|m| (m.file, m.block)), Some(("src/lib.rs".into(), Some(0))));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn super_of_a_file_module_an_inline_module_and_a_root() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let util = rust_file_module("src/util.rs", cx);
    assert_eq!(rust_super_module(&util, cx).map(|m| m.file).as_deref(), Some("src/lib.rs"));
    let inner = rust_submodule(&util, "inner", cx, 0).expect("inner");
    let up = rust_super_module(&inner, cx).expect("util");
    assert_eq!((up.file.as_str(), up.block), ("src/util.rs", None));
    let root = rust_crate_root_module("src/util.rs", cx).expect("root");
    assert_eq!(rust_super_module(&root, cx), None);
}

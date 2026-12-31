// codechi:test rit
use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_file_module::rust_file_module;
use super::rust_module_within::rust_module_within;
use super::rust_submodule::rust_submodule;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

// fork 4fdda779 name-matcher.ts:10609-10620
#[test]
fn zut_r18_claimed_file_is_within_its_declaring_module() {
    let mut ctx = ::resolve_base::context::MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "mod scaling;");
    ctx.add_file("src/scaling.rs", "#[cfg(test)]\n#[path = \"../tests/unit/scaling_tests.rs\"]\nmod tests;");
    ctx.add_file("tests/unit/scaling_tests.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let inner = rust_file_module("tests/unit/scaling_tests.rs", cx);
    let outer = rust_file_module("src/scaling.rs", cx);
    assert!(rust_module_within(&inner, &outer, cx));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_is_within_itself_its_parents_block_and_its_crate_root() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let util = rust_file_module("src/util.rs", cx);
    let inner = rust_submodule(&util, "inner", cx, 0).expect("inner");
    let root = rust_crate_root_module("src/lib.rs", cx).expect("root");
    let models = rust_file_module("src/models.rs", cx);
    assert!(rust_module_within(&inner, &util, cx));
    assert!(!rust_module_within(&util, &inner, cx));
    assert!(rust_module_within(&util, &root, cx));
    assert!(!rust_module_within(&models, &util, cx));
}

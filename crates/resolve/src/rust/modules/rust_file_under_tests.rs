// codechi:test rit
use super::rust_file_under::rust_file_under;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "mod scaling;\nmod other;");
    ctx.add_file("src/scaling.rs", "#[cfg(test)]\n#[path = \"../tests/unit/scaling_tests.rs\"]\nmod tests;");
    ctx.add_file("src/other.rs", "#[path = \"../tests/unit/other_tests.rs\"] mod tests;");
    ctx.add_file("src/scaling/inner.rs", "");
    ctx.add_file("tests/unit/scaling_tests.rs", "#[path = \"nested.rs\"] mod nested;");
    ctx.add_file("tests/unit/nested.rs", "");
    ctx.add_file("tests/unit/other_tests.rs", "");
    ctx
}

// fork 4fdda779 name-matcher.ts:3036-3052
#[test]
fn zut_r18_a_file_a_path_inside_the_owner_loads_is_under_it() {
    let ctx = project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert!(rust_file_under("tests/unit/scaling_tests.rs", "src/scaling", "src/scaling.rs", cx));
    assert!(rust_file_under("tests/unit/nested.rs", "src/scaling", "src/scaling.rs", cx));
    assert!(!rust_file_under("tests/unit/other_tests.rs", "src/scaling", "src/scaling.rs", cx));
}

// fork 4fdda779 name-matcher.ts:3036-3052
#[test]
fn zut_r18_a_file_below_the_owners_directory_is_under_it_and_the_owner_itself_is_not() {
    let ctx = project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert!(rust_file_under("src/scaling/inner.rs", "src/scaling", "src/scaling.rs", cx));
    assert!(!rust_file_under("src/scaling.rs", "src/scaling", "src/scaling.rs", cx));
    assert!(!rust_file_under("src/other.rs", "src/scaling", "src/scaling.rs", cx));
}

// codechi:test rit
use super::cargo_workspace_crate_map::cargo_workspace_crate_map;
use super::workspace_crate_map::workspace_crate_map;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

fn workspace() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[workspace]\nmembers = [\"app\", \"crates/*\"]");
    ctx.add_disk_file("app/Cargo.toml", "[package]\nname = \"app\"");
    ctx.add_disk_file("crates/my-core/Cargo.toml", "[package]\nname = \"my-core\"");
    ctx
}

#[test]
fn empty_context_has_no_workspace_crates() {
    assert_eq!(workspace_crate_map(&MemoryContext::default()), Vec::<(String, String)>::new());
}

#[test]
fn workspace_members_follow_discovery_order_by_crate_name() {
    let ctx = workspace();
    let pairs = workspace_crate_map(&ctx);
    assert_eq!(
        pairs,
        vec![("app".to_string(), "app".to_string()), ("my_core".to_string(), "crates/my-core".to_string())]
    );
    assert_eq!(pairs, cargo_workspace_crate_map(RustCx { ctx: &ctx, memo: &RustMemo::default() }).to_vec());
}

#[test]
fn repeated_calls_return_the_same_workspace_pairs() {
    let ctx = workspace();
    let first = workspace_crate_map(&ctx);
    let second = workspace_crate_map(&ctx);
    assert_eq!(first, second);
    assert_eq!(
        second,
        vec![("app".to_string(), "app".to_string()), ("my_core".to_string(), "crates/my-core".to_string())]
    );
}

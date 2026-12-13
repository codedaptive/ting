use ::resolve_base_model::context::MemoryContext;
use resolve_scope_data::RustMemo;
use resolve_rust_context::{RustCx, cargo_workspace_crate_map};
use resolve_rust_roots::workspace_crate_map;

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

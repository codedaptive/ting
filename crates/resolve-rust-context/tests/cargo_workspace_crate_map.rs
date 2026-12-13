use ::resolve_base_model::context::MemoryContext;
use resolve_scope_data::RustMemo;
use resolve_rust_context::{RustCx, cargo_workspace_crate_map};
use std::sync::Arc;

#[test]
fn a_later_member_overwrites_in_place_and_the_map_is_read_once_per_memo() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[workspace]\nmembers = ['a', 'b', 'c']");
    for (dir, name) in [("a", "my-core"), ("b", "other"), ("c", "my-core")] {
        ctx.add_disk_file(&format!("{dir}/Cargo.toml"), &format!("[package]\nname = '{name}'"));
    }
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let map = cargo_workspace_crate_map(cx);
    assert_eq!(&*map, &[("my_core".into(), "c".into()), ("other".into(), "b".into())]);
    assert!(Arc::ptr_eq(&map, &cargo_workspace_crate_map(cx)));
}

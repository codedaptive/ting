// codechi:test rit
use super::rust_visible_use_at::rust_visible_use_at;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_blocks_use_is_visible_inside_it_and_a_modules_everywhere_in_it() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let text = ctx.read_file("src/caller.rs").unwrap_or_default();
    let inside = text.find("deep();").unwrap_or(0);
    let deep = rust_visible_use_at("deep", "src/caller.rs", inside, cx).expect("bound");
    assert!(deep.block.is_some() && deep.paths.len() == 1);
    assert_eq!(rust_visible_use_at("deep", "src/caller.rs", 0, cx), None);
    let take = rust_visible_use_at("take", "src/caller.rs", inside, cx).expect("bound");
    assert_eq!(take.block, None);
    let fs = rust_visible_use_at("fs", "src/caller.rs", inside, cx).expect("bound");
    assert!(fs.paths.is_empty() && fs.std.len() == 1);
}

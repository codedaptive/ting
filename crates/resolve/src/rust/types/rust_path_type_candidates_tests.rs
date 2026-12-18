// codechi:test rit
use super::rust_path_type_candidates;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_module_walk_selects_its_item_and_keeps_discovery_order() {
    let ctx = rust_project(&[
        ("src/lib.rs", "pub mod a;\npub mod b;\n"),
        ("src/a.rs", "pub struct Item;"),
        ("src/b.rs", "pub struct Item;"),
    ]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let nodes = rust_path_type_candidates(
        ctx.get_nodes_by_name("Item"),
        &["crate".into(), "b".into()],
        "Item",
        "src/lib.rs",
        0,
        cx,
    );
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].file_path, "src/b.rs");
}

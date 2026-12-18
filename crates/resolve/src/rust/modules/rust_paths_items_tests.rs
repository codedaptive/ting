// codechi:test rit
use super::rust_paths_items::rust_paths_items;
use ::resolve_base::context::ResolutionContext;
use crate::rust::uses::rust_uses_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_ids_of_what_the_paths_name() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let take = ctx.get_nodes_by_name("take").remove(0).id;
    let uses = rust_uses_of("src/caller.rs", cx);
    let ids = rust_paths_items(&uses.paths["take"], "src/caller.rs", cx).expect("followed");
    assert_eq!(ids.into_iter().collect::<Vec<_>>(), [take]);
    let mut broken = uses.paths["take"].clone();
    broken[0].segs = vec!["crate".into(), "nowhere".into(), "take".into()];
    assert_eq!(rust_paths_items(&broken, "src/caller.rs", cx), None);
}

#[test]
fn review_path_order_preserves_discovery_and_deduplicates_repeated_paths() {
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::test_support::node;
    use ::shared::Language;
    use ::shared::NodeKind;
    use ::shared::Visibility;
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "pub mod util;\n");
    ctx.add_file("src/util.rs", "pub fn take() {}\npub fn take() {}\n");
    ctx.add_file("src/caller.rs", "use crate::util::take;\n");
    for (id, line) in [("z-first", 1), ("a-second", 2)] {
        let mut n = node(
            id,
            NodeKind::Function,
            "take",
            "take",
            "src/util.rs",
            Language::Rust,
            line,
        );
        n.visibility = Some(Visibility::Public);
        ctx.add_node(n);
    }
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let uses = rust_uses_of("src/caller.rs", cx);
    let mut paths = uses.paths["take"].clone();
    paths.extend(paths.clone());
    let ids = rust_paths_items(&paths, "src/caller.rs", cx).expect("followed");
    assert_eq!(ids.into_iter().collect::<Vec<_>>(), ["z-first", "a-second"]);
}

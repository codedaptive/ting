// codechi:test rit
use super::swift_decl_of::swift_decl_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_project_type_and_an_extended_outside_one() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "A.swift",
        "class Leaf: Base {}\nextension Sequence: Marker {}\n",
    );
    let mut leaf = node(
        "1",
        NodeKind::Class,
        "Leaf",
        "Leaf",
        "A.swift",
        Language::Swift,
        1,
    );
    leaf.end_line = 1;
    let mut seq = node(
        "2",
        NodeKind::Class,
        "Sequence",
        "Sequence",
        "A.swift",
        Language::Swift,
        2,
    );
    seq.end_line = 2;
    ctx.add_node(leaf);
    ctx.add_node(seq);
    assert_eq!(
        swift_decl_of("Leaf", &ctx),
        (vec!["Base".to_string()], true)
    );
    assert_eq!(
        swift_decl_of("Sequence", &ctx),
        (vec!["Marker".to_string()], false)
    );
}

#[test]
fn std_and_system_types_bring_their_own_supers() {
    let ctx = MemoryContext::default();
    assert_eq!(
        swift_decl_of("Collection", &ctx),
        (vec!["Sequence".to_string()], false)
    );
    assert_eq!(
        swift_decl_of("UIButton", &ctx),
        (vec!["UIControl".to_string()], false)
    );
}

mod integration {
    use super::*;
    use crate::driver::{next_run_id, RunScope};
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::store::StoreBatch;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_swift_decl_memo_is_scoped_to_a_run() {
        let t = TempStore::new("swift-decl-run");
        t.write("M.swift", "class MemoLeaf: Base {}\n");
        let mut leaf = node("m", NodeKind::Class, "MemoLeaf", "MemoLeaf", "M.swift", Language::Swift, 1);
        leaf.end_line = 1;
        t.store.write_batch(&StoreBatch {
            nodes: &[leaf],
            ..StoreBatch::default()
        }).expect("write fixture");
        let ctx = StoreContext::new(&t.store, t.root());
        let ask = |calls| {
            assert_eq!(swift_decl_of("MemoLeaf", &ctx), (vec!["Base".to_string()], true));
            assert_eq!(ctx.profile().methods["read_file"].calls, calls);
        };
        {
            let _run = RunScope::enter(next_run_id());
            for calls in [1, 1] {
                ask(calls);
            }
        }
        {
            let _run = RunScope::enter(next_run_id());
            ask(2);
        }
        for calls in [3, 4] {
            ask(calls);
        }
    }
}

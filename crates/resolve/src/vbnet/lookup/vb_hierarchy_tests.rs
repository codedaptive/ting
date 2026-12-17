// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_hierarchy;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:604-607: the type and what it inherits, nearest first.
#[test]
fn zut_vb_hierarchy_lists_the_nodes_nearest_first() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("C.vb", "Public Class Child\n    Inherits Parent\nEnd Class\nPublic Class Parent\n    Inherits Grand\nEnd Class\nPublic Class Grand\nEnd Class\n");
    let child = vb("child", NodeKind::Class, "Child", "Child", "C.vb", 1, 3);
    for n in [
        child.clone(),
        vb("parent", NodeKind::Class, "Parent", "Parent", "C.vb", 4, 6),
        vb("grand", NodeKind::Class, "Grand", "Grand", "C.vb", 7, 8),
    ] {
        ctx.add_node(n);
    }
    let got: Vec<String> = vb_hierarchy(&child, &ctx).into_iter().map(|n| n.id).collect();
    assert_eq!(got, ["child", "parent", "grand"]);
}

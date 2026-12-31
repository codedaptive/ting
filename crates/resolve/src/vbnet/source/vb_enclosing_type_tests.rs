// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_enclosing_type;
use ::resolve_base::context::MemoryContext;
use ::shared::NodeKind;

// Fork vbnet-receivers.ts:744-751: the class around a nested type, not a Module nor a namespace.
#[test]
fn zut_vb_enclosing_type_is_the_class_not_a_module() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "N.vb",
        "Public Class Outer\n    Public Class Inner\n    End Class\nEnd Class\nPublic Module Tools\n    Public Class Helper\n    End Class\nEnd Module\n",
    );
    let inner = vb("inner", NodeKind::Class, "Inner", "Outer::Inner", "N.vb", 2, 3);
    let helper = vb("helper", NodeKind::Class, "Helper", "Tools::Helper", "N.vb", 6, 7);
    let outer = vb("outer", NodeKind::Class, "Outer", "Outer", "N.vb", 1, 4);
    let thing = vb("thing", NodeKind::Class, "Thing", "Ns::Thing", "N.vb", 9, 10);
    for n in [
        outer.clone(),
        inner.clone(),
        vb("tools", NodeKind::Class, "Tools", "Tools", "N.vb", 5, 8),
        helper.clone(),
        vb("ns", NodeKind::Namespace, "Ns", "Ns", "N.vb", 9, 10),
        thing.clone(),
    ] {
        ctx.add_node(n);
    }
    let rows = [(inner, Some("outer")), (helper, None), (outer, None), (thing, None)];
    for (n, want) in rows {
        assert_eq!(vb_enclosing_type(&n, &ctx).map(|p| p.id).as_deref(), want, "{}", n.id);
    }
}

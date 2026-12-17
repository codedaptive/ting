// codechi:test rit
use super::super::vb_test_support::vb;
use super::{vb_project_types_named, VB_TYPE_KINDS};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork vbnet-receivers.ts:437-440: VB.NET nodes of the kinds, named the name case aside.
#[test]
fn zut_vb_project_types_named_filters_by_kind_and_language() {
    let mut ctx = MemoryContext::default();
    for n in [
        vb("class", NodeKind::Class, "Widget", "Widget", "A.vb", 1, 5),
        vb("struct", NodeKind::Struct, "WIDGET", "Ns::WIDGET", "B.vb", 1, 5),
        vb("method", NodeKind::Method, "widget", "M::widget", "C.vb", 1, 5),
        vb("gadget", NodeKind::Class, "Gadget", "Gadget", "D.vb", 1, 5),
        node("cs", NodeKind::Class, "Widget", "Widget", "W.cs", Language::Csharp, 1),
    ] {
        ctx.add_node(n);
    }
    let rows: [(&[NodeKind], &[&str]); 2] =
        [(&VB_TYPE_KINDS, &["class", "struct"]), (&[NodeKind::Method], &["method"])];
    for (kinds, want) in rows {
        let got = vb_project_types_named("wIdGeT", &ctx, kinds);
        assert_eq!(got.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), want, "{kinds:?}");
    }
}

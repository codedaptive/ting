// codechi:test rit
use super::vb_member_on;
use crate::vbnet::types::VbType;
use crate::vbnet::vb_test_support::{reference, vb};
use ::resolve_base::context::MemoryContext;
use ::shared::{Node, NodeKind};

/// `Child` inherits `Base(Of Widget)`; `Base(Of T)` declares `Value As T` and `Go()`.
fn fixture() -> (MemoryContext, Vec<Node>) {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "M.vb",
        "Public Class Base(Of T)\n    Public Value As T\n    Sub Go()\n    End Sub\nEnd Class\nPublic Class Child\n    Inherits Base(Of Widget)\n    Public Count As Integer\nEnd Class\nPublic Class Widget\nEnd Class\n",
    );
    let nodes = vec![
        vb("base", NodeKind::Class, "Base", "Base", "M.vb", 1, 5),
        vb("value", NodeKind::Field, "Value", "Base::Value", "M.vb", 2, 2),
        vb("go", NodeKind::Method, "Go", "Base::Go", "M.vb", 3, 4),
        vb("child", NodeKind::Class, "Child", "Child", "M.vb", 6, 9),
        vb("count", NodeKind::Field, "Count", "Child::Count", "M.vb", 8, 8),
        vb("widget", NodeKind::Class, "Widget", "Widget", "M.vb", 10, 11),
    ];
    for n in &nodes {
        ctx.add_node(n.clone());
    }
    (ctx, nodes)
}

// Fork vbnet-receivers.ts:1125-1152: own members first, then inherited ones with the ancestry's type arguments; the
// default fit is a method, or a value with `with_values`; an owner's arguments are those `typed` writes.
#[test]
fn zut_vb_member_on() {
    let (ctx, nodes) = fixture();
    let r = reference("x", "c.Count", "M.vb", 20);
    let child = std::slice::from_ref(&nodes[3]);
    let base = std::slice::from_ref(&nodes[0]);
    let foo = VbType { name: "Base".into(), args: Some(vec![VbType { name: "Foo".into(), ..VbType::default() }]), ..VbType::default() };
    let methods_only: &dyn Fn(&Node) -> bool = &|n: &Node| n.kind == NodeKind::Method;
    let rows: Vec<(&str, &[Node], &str, bool, Option<&VbType>, Option<&dyn Fn(&Node) -> bool>, Option<(&str, Option<&str>)>)> = vec![
        ("own value", child, "Count", true, None, None, Some(("count", None))),
        ("value not wanted", child, "Count", false, None, None, None),
        ("inherited method", child, "go", false, None, None, Some(("go", Some("Widget")))),
        ("inherited value", child, "Value", true, None, None, Some(("value", Some("Widget")))),
        ("fits refuses", child, "Count", true, None, Some(methods_only), None),
        ("typed owner", base, "Value", true, Some(&foo), None, Some(("value", Some("Foo")))),
        ("missing", child, "Nope", true, None, None, None),
    ];
    for (case, owners, name, with_values, typed, fits, expected) in rows {
        let got = vb_member_on(owners, name, &r, &ctx, with_values, typed, fits);
        let got = got.as_ref().map(|f| (f.node.id.as_str(), f.args.get("t").map(|t| t.name.as_str())));
        assert_eq!(got, expected, "{case}");
    }
}

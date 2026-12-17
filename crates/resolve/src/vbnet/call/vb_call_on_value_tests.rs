// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_call_on_value;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

// Fork vbnet-receivers.ts:1384-1408: the type's own method, else an indexed member as a read (none from itself), else
// an extension method for the type.
#[test]
fn zut_vb_call_on_value() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "V.vb",
        "Imports System.Runtime.CompilerServices\nPublic Class Holder\n    Sub Run()\n    End Sub\n    Public Property Items As List(Of Integer)\nEnd Class\nModule Ext\n    <Extension> Function Shout(h As Holder) As String\n    End Function\nEnd Module\n",
    );
    let holder = vb("holder", NodeKind::Class, "Holder", "Holder", "V.vb", 2, 6);
    for n in [
        holder.clone(),
        vb("run", NodeKind::Method, "Run", "Holder::Run", "V.vb", 3, 4),
        vb("items", NodeKind::Property, "Items", "Holder::Items", "V.vb", 5, 5),
        vb("ext", NodeKind::Class, "Ext", "Ext", "V.vb", 7, 10),
        vb("shout", NodeKind::Method, "Shout", "Ext::Shout", "V.vb", 8, 9),
    ] {
        ctx.add_node(n);
    }
    let t = VbType { name: "Holder".to_string(), ..VbType::default() };
    let owners = [holder];
    let none: &[Node] = &[];
    // (case, owners, method, reading node, expected target, confidence and edge kind)
    let rows: [(&str, &[Node], &str, &str, Option<(&str, f64, Option<EdgeKind>)>); 6] = [
        ("own method", &owners, "Run", "caller", Some(("run", 0.9, None))),
        ("indexed property", &owners, "Items", "caller", Some(("items", 0.9, Some(EdgeKind::References)))),
        ("indexed property read in itself", &owners, "Items", "items", None),
        ("extension for the type", &owners, "Shout", "caller", Some(("shout", 0.85, None))),
        ("outside type, extension for its name", none, "Shout", "caller", Some(("shout", 0.85, None))),
        ("nothing of that name", &owners, "Nope", "caller", None),
    ];
    for (case, owners, method, from, want) in rows {
        let r = uref(from, method, ReferenceKind::Edge(EdgeKind::Calls), "C.vb", Language::Vbnet, 4);
        let got = vb_call_on_value(&t, owners, method, &r, &ctx, &|_| false);
        assert_eq!(
            got.as_ref().map(|g| (g.target_node_id.as_str(), g.confidence, g.edge_kind)),
            want,
            "{case}"
        );
        if let Some(g) = got {
            assert_eq!(g.resolved_by, ResolvedBy::InstanceMethod, "{case}");
        }
    }
}

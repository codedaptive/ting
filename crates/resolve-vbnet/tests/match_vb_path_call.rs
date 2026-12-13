use resolve_vbnet::match_vb_path_call;
use resolve_base_model::test_support::node;
use shared_model::Node;
fn vb(id: &str, kind: NodeKind, name: &str, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, name, qn, file, Language::Vbnet, start);
    n.end_line = end;
    n
}
use ::resolve_base_model::context::MemoryContext;
use ::resolve_base_model::test_support::uref;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

// Fork vbnet-receivers.ts:1806-1823: a `With` block's call through a path resolves on the path's value type; a path
// through a type's name, or a name that is no member path, gives nothing.
#[test]
fn resolves_path_call() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "H.vb",
        "Public Class Helper\n    Public Sub Run()\n    End Sub\nEnd Class\nPublic Class Form\n    Private _h As Helper\n    Sub Go()\n        With Me._h\n            .Run()\n        End With\n    End Sub\nEnd Class\n",
    );
    for n in [
        vb("helper", NodeKind::Class, "Helper", "Helper", "H.vb", 1, 4),
        vb("run", NodeKind::Method, "Run", "Helper::Run", "H.vb", 2, 3),
        vb("form", NodeKind::Class, "Form", "Form", "H.vb", 5, 12),
        vb("h", NodeKind::Field, "_h", "Form::_h", "H.vb", 6, 6),
        vb("go", NodeKind::Method, "Go", "Form::Go", "H.vb", 7, 11),
    ] {
        ctx.add_node(n);
    }
    // (case, reference name, expected target and confidence)
    for (case, name, want) in [
        ("typed field through Me", "Me._h.Run", Some(("run", 0.9))),
        ("through a type's name", "Helper.Run", None),
        ("no member path", "Run", None),
    ] {
        let r = uref("go", name, ReferenceKind::Edge(EdgeKind::Calls), "H.vb", Language::Vbnet, 9);
        let got = match_vb_path_call(&r, &ctx, &|_| false);
        assert_eq!(got.as_ref().map(|g| (g.target_node_id.as_str(), g.confidence)), want, "{case}");
        if let Some(g) = got {
            assert_eq!(g.resolved_by, ResolvedBy::InstanceMethod, "{case}");
            assert_eq!(g.edge_kind, None, "{case}");
        }
    }
}

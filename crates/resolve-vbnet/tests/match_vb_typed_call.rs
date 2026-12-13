use resolve_base_model::test_support::node;
use shared_model::Node;
fn vb(id: &str, kind: NodeKind, name: &str, qn: &str, file: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, name, qn, file, Language::Vbnet, start);
    n.end_line = end;
    n
}
use resolve_vbnet::match_vb_typed_call;
use ::resolve_base_model::context::MemoryContext;
use ::resolve_base_model::test_support::uref;
use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

/// The answer as (target, confidence, strategy, edge kind, second targets).
type Answer = (&'static str, f64, ResolvedBy, Option<EdgeKind>, &'static [&'static str]);

// Fork vbnet-receivers.ts:1347-1382: undefined (outer None) for no single name, an `Object` or unknown type, an unbound
// name naming no type; null (Some(None)) for two types or nothing to call; a typed value's method; a shared call on a
// type's name, its method or a read of an indexed member through the type.
#[test]
fn resolves_typed_call() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "V.vb",
        "Public Class Holder\n    Sub Run()\n    End Sub\n    Public Shared Sub Reset()\n    End Sub\n    Public Shared Items As List(Of Integer)\nEnd Class\nPublic Class Caller\n    Sub Go(h As Holder, o As Object, d As Helper)\n        h.Run()\n    End Sub\nEnd Class\n",
    );
    ctx.add_file("H.vb", "Public Class Helper\nEnd Class\nPublic Class Helper\nEnd Class\n");
    let mut reset = vb("reset", NodeKind::Method, "Reset", "Holder::Reset", "V.vb", 4, 5);
    reset.is_static = Some(true);
    let mut items = vb("items", NodeKind::Field, "Items", "Holder::Items", "V.vb", 6, 6);
    items.is_static = Some(true);
    for n in [
        vb("holder", NodeKind::Class, "Holder", "Holder", "V.vb", 1, 7),
        vb("run", NodeKind::Method, "Run", "Holder::Run", "V.vb", 2, 3),
        reset,
        items,
        vb("caller", NodeKind::Class, "Caller", "Caller", "V.vb", 8, 12),
        vb("go", NodeKind::Method, "Go", "Caller::Go", "V.vb", 9, 11),
        vb("alpha_helper", NodeKind::Class, "Helper", "Alpha::Helper", "H.vb", 1, 2),
        vb("beta_helper", NodeKind::Class, "Helper", "Beta::Helper", "H.vb", 3, 4),
    ] {
        ctx.add_node(n);
    }
    // (receiver, method, expected: None the fork's undefined, Some(None) its null)
    let rows: [(&str, &str, Option<Option<Answer>>); 10] = [
        ("h", "Run", Some(Some(("run", 0.9, ResolvedBy::InstanceMethod, None, &[])))),
        // Typed, and neither the type nor an extension has it.
        ("h", "Nope", Some(None)),
        // A late-bound call.
        ("o", "Run", None),
        // A type name meaning two project types.
        ("d", "Run", Some(None)),
        ("Holder", "Reset", Some(Some(("reset", 0.85, ResolvedBy::QualifiedName, None, &[])))),
        (
            "Holder",
            "Items",
            Some(Some(("items", 0.85, ResolvedBy::QualifiedName, Some(EdgeKind::References), &["holder"]))),
        ),
        ("Holder", "Nope", Some(None)),
        ("Helper", "Run", Some(None)),
        ("Nope", "Run", None),
        ("h.x", "Run", None),
    ];
    for (receiver, method, want) in rows {
        let r = uref("go", &format!("{receiver}.{method}"), ReferenceKind::Edge(EdgeKind::Calls), "V.vb", Language::Vbnet, 10);
        let got = match_vb_typed_call(receiver, method, &r, &ctx, &|_| false);
        let got = got.map(|answer| {
            answer.map(|g| {
                let also: Vec<String> = g.also_targets.iter().map(|a| a.target_node_id.clone()).collect();
                (g.target_node_id, g.confidence, g.resolved_by, g.edge_kind, also)
            })
        });
        let want = want.map(|answer| {
            answer.map(|(id, confidence, by, kind, also)| {
                (id.to_string(), confidence, by, kind, also.iter().map(|a| a.to_string()).collect::<Vec<_>>())
            })
        });
        assert_eq!(got, want, "{receiver}.{method}");
    }
}

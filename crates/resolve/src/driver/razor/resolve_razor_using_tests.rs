// codechi:test rit
use super::resolve_razor_using::resolve_razor_using;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

// Fork index.ts:3938-3955: exactly one node over the usings answers at 0.9 by import; a qualified name, a name no
// using reaches, or two nodes, answer nothing.
#[test]
fn zut_resolve_razor_using_answers_only_one_node() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Pages/Index.razor", "@using Lib.Models\n@using Lib.Twice\n");
    for (id, qn) in [("widget", "Lib.Models::Widget"), ("twice-a", "Lib.Models::Twice"), ("twice-b", "Lib.Twice::Twice")] {
        ctx.add_node(node(id, NodeKind::Class, qn.rsplit("::").next().unwrap_or(qn), qn, "Lib.cs", Language::Csharp, 1));
    }
    let rows = [
        ("one node", "Widget", Some("widget")),
        ("two nodes", "Twice", None),
        ("no using reaches it", "Gadget", None),
        ("dotted name", "Lib.Models.Widget", None),
        ("scoped name", "Models::Widget", None),
    ];
    for (label, name, expected) in rows {
        let r = uref("caller", name, EdgeKind::References.into(), "Pages/Index.razor", Language::Razor, 4);
        let found = resolve_razor_using(&r, &ctx, &Default::default());
        assert!(found.as_ref().is_none_or(|f| f.confidence == 0.9 && f.resolved_by == ResolvedBy::Import), "{label}");
        assert_eq!(found.map(|f| f.target_node_id).as_deref(), expected, "{label}");
    }
}

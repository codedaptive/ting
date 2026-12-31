// codechi:test rit
use super::super::vb_test_support::vb;
use super::vb_extension_for;
use crate::vbnet::types::VbType;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

// Fork vbnet-receivers.ts:1298-1345: exact extensions at 0.85, the lone loose one at 0.7, the BCL refusal first.
#[test]
fn zut_vb_extension_for_picks_the_extension_a_call_reaches() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "G.vb",
        "Public Class Greeter\nEnd Class\nPublic Class Base\nEnd Class\nPublic Class Child\n    Inherits Base\nEnd Class\n",
    );
    ctx.add_file(
        "E.vb",
        "Imports System.Runtime.CompilerServices\nModule Ext\n    <Extension> Function Shout(s As Greeter) As String\n    End Function\n    <Extension> Function ShoutBase(b As Base) As String\n    End Function\n    <Extension> Function Trim(s As String) As String\n    End Function\n    <Extension> Function Polish(Of T)(x As T) As T\n    End Function\n    <Extension> Function Sort(Of T)(x As T) As T\n    End Function\n    Function Plain(w As Widget) As String\n    End Function\nEnd Module\n",
    );
    let greeter = vb("greeter", NodeKind::Class, "Greeter", "Greeter", "G.vb", 1, 2);
    let child = vb("child", NodeKind::Class, "Child", "Child", "G.vb", 5, 7);
    for n in [greeter.clone(), vb("base", NodeKind::Class, "Base", "Base", "G.vb", 3, 4), child.clone()] {
        ctx.add_node(n);
    }
    for (id, name, line) in
        [("shout", "Shout", 3), ("shoutbase", "ShoutBase", 5), ("trim", "Trim", 7), ("polish", "Polish", 9), ("sort", "Sort", 11), ("plain", "Plain", 13)]
    {
        ctx.add_node(vb(id, NodeKind::Method, name, &format!("Ext::{name}"), "E.vb", line, line + 1));
    }
    // `Sort` is on the fork's VBNET_STD_METHODS list; `Polish` is not.
    let is_std = |n: &str| n.eq_ignore_ascii_case("sort");
    let none: &[Node] = &[];
    // (case, type, owners, method, expected target and confidence)
    let rows: [(&str, VbType, &[Node], &str, Option<(&str, f64)>); 6] = [
        ("declared for the type", named("Greeter"), &[greeter], "Shout", Some(("shout", 0.85))),
        ("declared for a base type", named("Child"), &[child], "ShoutBase", Some(("shoutbase", 0.85))),
        // String's own Trim refuses before the String extension is looked at.
        ("BCL instance method", named("String"), none, "Trim", None),
        ("lone generic on an outside type", named("Widget"), none, "Polish", Some(("polish", 0.7))),
        ("lone generic, standard name", named("Widget"), none, "Sort", None),
        // Plain carries no <Extension> attribute.
        ("no extension", named("Widget"), none, "Plain", None),
    ];
    for (case, t, owners, method, want) in rows {
        let r = uref("caller", method, ReferenceKind::Edge(EdgeKind::Calls), "C.vb", Language::Vbnet, 4);
        let got = vb_extension_for(&t, owners, method, &r, &ctx, &is_std);
        assert_eq!(
            got.as_ref().map(|g| (g.target_node_id.as_str(), g.confidence)),
            want,
            "{case}"
        );
        if let Some(g) = got {
            assert_eq!(g.resolved_by, ResolvedBy::InstanceMethod, "{case}");
            assert_eq!(g.original, r, "{case}");
        }
    }
}

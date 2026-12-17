// codechi:test rit
//! A class's own method of a name. Expected values from fork name-matcher.ts:31087-31095.

use super::find_own_method::find_own_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn cs(kind: NodeKind, qn: &str, file: &str) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    node(qn, kind, name, qn, file, Language::Csharp, 1)
}

/// Each row: the class, the method name and the qualified name of the method found.
#[test]
fn zut_find_own_method() {
    let mut ctx = MemoryContext::default();
    for n in [
        cs(NodeKind::Class, "App::Store", "Store.cs"),
        cs(NodeKind::Method, "App::Store::Save", "Store.cs"),
        cs(NodeKind::Method, "Store::Load", "Store.cs"),
        cs(NodeKind::Method, "Other::Store::Drop", "Store.cs"),
        cs(NodeKind::Method, "App::Base::Close", "Store.cs"),
        cs(NodeKind::Method, "App::Store::Open", "Elsewhere.cs"),
        cs(NodeKind::Property, "App::Store::Size", "Store.cs"),
    ] {
        ctx.add_node(n);
    }
    let store = cs(NodeKind::Class, "App::Store", "Store.cs");
    let rows = [
        ("exact qualified name", "Save", Some("App::Store::Save")),
        ("the class name alone", "Load", Some("Store::Load")),
        ("the class name at the end", "Drop", Some("Other::Store::Drop")),
        ("another class's method", "Close", None),
        ("a method in another file", "Open", None),
        ("not a method", "Size", None),
    ];
    for (label, name, expected) in rows {
        let found = find_own_method(&store, name, &ctx, None);
        assert_eq!(found.map(|m| m.qualified_name).as_deref(), expected, "{label}");
    }
}

//! `resolve_all`: the prerequisite order, the counts, and denormalized fields filled from the from-node.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::node;
use ::shared_model::{EdgeKind, Language, NodeKind, UnresolvedReference};
use resolve_driver::ReferenceResolver;

fn reference(name: &str, kind: EdgeKind, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        line,
        column: 0,
        file_path: None,
        language: None,
        candidates: None,
        row_id: None,
    }
}

fn graph() -> ::resolve_context_memory::MemoryContext {
    context_of(vec![
        node(
            "caller",
            NodeKind::Function,
            "run",
            "a.ts::run",
            "a.ts",
            Language::Typescript,
            1,
        ),
        node(
            "util",
            NodeKind::Function,
            "helper",
            "u.ts::helper",
            "u.ts",
            Language::Typescript,
            1,
        ),
        node(
            "base",
            NodeKind::Class,
            "Base",
            "b.ts::Base",
            "b.ts",
            Language::Typescript,
            1,
        ),
    ])
}

#[test]
fn the_file_and_language_come_from_the_from_node() {
    let ctx = graph();
    let result =
        ReferenceResolver::new(&ctx).resolve_all(&[reference("helper", EdgeKind::Calls, 2)]);
    let original = &result.resolved[0].original;
    assert_eq!(
        (original.file_path.as_str(), original.language),
        ("a.ts", Language::Typescript)
    );
}

#[test]
fn a_cross_language_collision_makes_no_call_or_constructor_edge() {
    let ctx = context_of(vec![
        node(
            "py:class",
            NodeKind::Class,
            "ForeignThing",
            "foreign.py::ForeignThing",
            "foreign.py",
            Language::Python,
            1,
        ),
        node(
            "py:fn",
            NodeKind::Function,
            "mystery",
            "foreign.py::mystery",
            "foreign.py",
            Language::Python,
            3,
        ),
        node(
            "build",
            NodeKind::Function,
            "build",
            "caller.ts::build",
            "caller.ts",
            Language::Typescript,
            1,
        ),
        node(
            "consumer",
            NodeKind::Function,
            "consumer",
            "Caller.swift::consumer",
            "Caller.swift",
            Language::Swift,
            1,
        ),
    ]);
    let refs = [
        UnresolvedReference {
            from_node_id: "build".into(),
            ..reference("ForeignThing", EdgeKind::Instantiates, 1)
        },
        UnresolvedReference {
            from_node_id: "consumer".into(),
            ..reference("mystery", EdgeKind::Calls, 1)
        },
    ];
    let resolver = ReferenceResolver::new(&ctx);
    let result = resolver.resolve_all(&refs);
    assert!(result.resolved.is_empty());
    assert_eq!(result.unresolved.len(), 2);
    assert!(resolver.create_edges(&result.resolved).is_empty());
}

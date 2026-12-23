// codechi:test rit
//! `resolve_all`: the prerequisite order, the counts, and denormalized fields filled from the from-node.

use super::ReferenceResolver;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::UnresolvedReference;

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
        ..Default::default()
    }
}

fn graph() -> ::resolve_base::context::MemoryContext {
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
fn prerequisites_resolve_first_and_keep_that_order_in_the_result() {
    let ctx = graph();
    let refs = [
        reference("helper", EdgeKind::Calls, 2),
        reference("Base", EdgeKind::Extends, 3),
        reference("ghost", EdgeKind::Calls, 4),
        reference("Base", EdgeKind::Implements, 5),
    ];
    let result = ReferenceResolver::new(&ctx).resolve_all(&refs);
    let order: Vec<u32> = result.resolved.iter().map(|m| m.original.line).collect();
    assert_eq!(order, [3, 5, 2]);
    assert_eq!(result.unresolved.len(), 1);
    assert_eq!(result.unresolved[0].reference_name, "ghost");
}

#[test]
fn the_stats_count_total_resolved_unresolved_and_methods() {
    let ctx = graph();
    let refs = [
        reference("helper", EdgeKind::Calls, 2),
        reference("Base", EdgeKind::Extends, 3),
        reference("ghost", EdgeKind::Calls, 4),
    ];
    let stats = ReferenceResolver::new(&ctx).resolve_all(&refs).stats;
    assert_eq!((stats.total, stats.resolved, stats.unresolved), (3, 2, 1));
    assert_eq!(stats.by_method.get("exact-match"), Some(&2));
    assert_eq!(stats.by_method.len(), 1);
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
fn nothing_in_nothing_out() {
    let ctx = graph();
    let result = ReferenceResolver::new(&ctx).resolve_all(&[]);
    assert_eq!(
        (
            result.stats.total,
            result.stats.resolved,
            result.stats.unresolved
        ),
        (0, 0, 0)
    );
    assert!(result.resolved.is_empty() && result.unresolved.is_empty());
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

// codechi:test zut
use super::resolve_chunk::resolve_chunk;
use super::ChunkOut;
use crate::driver::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node};
use ::shared::{EdgeKind, Language, NodeKind, UnresolvedReference};

fn reference(name: &str, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "caller".into(), reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(), line, column: 1,
        file_path: Some("a.rs".into()), language: Some(Language::Rust),
        candidates: None, row_id: None,
        ..Default::default()
    }
}

fn graph() -> ::resolve_base::context::MemoryContext {
    context_of(vec![
        node("caller", NodeKind::Function, "run", "a.rs::run", "a.rs", Language::Rust, 1),
        node("alpha", NodeKind::Function, "alpha", "a.rs::alpha", "a.rs", Language::Rust, 20),
    ])
}

#[test]
fn zut_a_chunk_ticks_every_64_and_gives_what_one_resolve_all_gives() {
    let ctx = graph();
    let refs: Vec<_> = (1..=130)
        .map(|line| reference(if line % 2 == 0 { "alpha" } else { "nowhere" }, line))
        .collect();
    let sequential = ReferenceResolver::new(&ctx);
    let result = sequential.resolve_all(&refs);
    let expected = ChunkOut {
        edges: sequential.create_edges(&result.resolved),
        type_member_edges: {
            let mut edges = sequential.unresolved_type_member_edges(&result.unresolved);
            edges.extend(sequential.type_qualified_call_edges(&result.resolved));
            edges
        },
        resolved: result.resolved,
        unresolved: result.unresolved,
        stats: result.stats,
    };
    assert_eq!(expected.stats.resolved, 65, "the fixture must resolve the alpha calls");
    assert_eq!(expected.stats.unresolved, 65);
    let mut ticks = Vec::new();
    let actual = resolve_chunk(&ReferenceResolver::new(&ctx), &refs, &mut |n| ticks.push(n));
    assert_eq!(ticks, [64, 64, 2]);
    assert_eq!(actual, expected);
}

#[test]
fn zut_an_empty_chunk_never_ticks() {
    let ctx = graph();
    let mut ticks = Vec::new();
    let out = resolve_chunk(&ReferenceResolver::new(&ctx), &[], &mut |n| ticks.push(n));
    assert!(ticks.is_empty());
    assert_eq!(out, ChunkOut::default());
}

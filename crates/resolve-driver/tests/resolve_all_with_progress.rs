//! `resolve_all_with_progress`: intermediate counts and the unchanged resolution result.
//! They run a real `ReferenceResolver` (`frameworks_for`'s RefCell cache, `initialize`'s cache clear).

use ::resolve_context_memory::MemoryContext;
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

fn graph() -> MemoryContext {
    context_of(vec![
        node(
            "caller", NodeKind::Function, "run", "a.ts::run", "a.ts",
            Language::Typescript, 1,
        ),
        node(
            "util", NodeKind::Function, "helper", "u.ts::helper", "u.ts",
            Language::Typescript, 1,
        ),
        node(
            "base", NodeKind::Class, "Base", "b.ts::Base", "b.ts",
            Language::Typescript, 1,
        ),
    ])
}

fn counts_for(len: usize) -> Vec<usize> {
    let ctx = graph();
    let refs = vec![reference("ghost", EdgeKind::Calls, 1); len];
    let mut counts = Vec::new();
    ReferenceResolver::new(&ctx).resolve_all_with_progress(&refs, &mut |n| counts.push(n));
    counts
}

#[test]
fn progress_excludes_the_end_at_300_references() {
    assert_eq!(counts_for(300), [100, 200]);
}

#[test]
fn progress_counts_restart_for_each_call() {
    let ctx = graph();
    let resolver = ReferenceResolver::new(&ctx);
    let refs = vec![reference("ghost", EdgeKind::Calls, 1); 101];
    let mut counts = Vec::new();
    resolver.resolve_all_with_progress(&refs, &mut |n| counts.push(n));
    resolver.resolve_all_with_progress(&refs, &mut |n| counts.push(n));
    assert_eq!(counts, [100, 100]);
}

#[test]
fn result_matches_resolve_all_with_prerequisites_and_missing_references() {
    let ctx = graph();
    let resolver = ReferenceResolver::new(&ctx);
    let mut refs = Vec::new();
    for group in 0..30 {
        refs.push(reference("helper", EdgeKind::Calls, group * 4 + 1));
        refs.push(reference("Base", EdgeKind::Extends, group * 4 + 2));
        refs.push(reference("ghost", EdgeKind::Calls, group * 4 + 3));
        refs.push(reference("Base", EdgeKind::Implements, group * 4 + 4));
    }
    let expected = resolver.resolve_all(&refs);
    let mut counts = Vec::new();
    let actual = resolver.resolve_all_with_progress(&refs, &mut |n| counts.push(n));

    assert_eq!(counts, [100]);
    assert_eq!((actual.stats.total, actual.stats.resolved, actual.stats.unresolved), (120, 90, 30));
    assert_eq!(actual.stats.by_method.get("exact-match"), Some(&90));
    assert_eq!(actual.stats.by_method.len(), 1);
    assert_eq!(actual.resolved[0].original.line, 2);
    assert_eq!(actual.resolved[59].original.line, 120);
    assert_eq!(actual.resolved[60].original.line, 1);
    assert_eq!(actual.resolved, expected.resolved);
    assert_eq!(actual.unresolved, expected.unresolved);
    assert_eq!(actual.stats, expected.stats);
}

//! `resolve_store_references`: the store's pending references resolved batch by batch, the edges written (first
//! edge wins, an edge whose end the store does not hold dropped), the failures parked and the counts.

use ::resolve_store_driver::resolve_store_references;
use ::resolve_store_results::StoreResolution;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_store::StoreContext;
use ::resolve_base_model::test_support::node;
use crate::support::TempStore;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::UnresolvedReference;
use ::store::StoreBatch;

fn reference(from: &str, name: &str, kind: EdgeKind, file: &str, line: u32) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: kind.into(),
        line,
        column: 4,
        file_path: Some(file.into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
    }
}

/// A caller, a helper, a base class and a subclass, with references stored in an order that puts the calls
/// before the `extends` they come after in the run.
fn project() -> TempStore {
    let t = crate::support::temp_store("store-driver");
    let ts = |id: &str, kind, name: &str, file: &str| {
        node(
            id,
            kind,
            name,
            &format!("{file}::{name}"),
            file,
            Language::Typescript,
            1,
        )
    };
    let nodes = [
        ts("caller", NodeKind::Function, "run", "a.ts"),
        ts("util", NodeKind::Function, "helper", "u.ts"),
        ts("base", NodeKind::Class, "Base", "b.ts"),
        ts("child", NodeKind::Class, "Child", "c.ts"),
    ];
    let references = [
        reference("caller", "helper", EdgeKind::Calls, "a.ts", 2),
        // The same call again: the same edge, which the store keeps once.
        reference("caller", "helper", EdgeKind::Calls, "a.ts", 2),
        reference("caller", "ghost", EdgeKind::Calls, "a.ts", 4),
        // A reference from a node the store does not hold: its edge is dropped (the fork's `insertEdges`).
        reference("nobody", "helper", EdgeKind::Calls, "a.ts", 9),
        reference("child", "Base", EdgeKind::Extends, "c.ts", 1),
        reference("child", "Missing", EdgeKind::Extends, "c.ts", 1),
    ];
    t.store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            references: &references,
            ..StoreBatch::default()
        })
        .expect("write");
    t
}

fn run(t: &TempStore, batch_size: usize) -> (StoreResolution, Vec<String>) {
    let ctx = StoreContext::new(&t.store, t.root());
    let out = resolve_store_references(&resolve_store_parallel::store_writer(&t.store), &ctx, None, batch_size).expect("resolve");
    assert_eq!(ctx.get_unresolved_supertype_names("child"), ["Missing"]);
    (out, stored_edges(t))
}

fn stored_edges(t: &TempStore) -> Vec<String> {
    let ids = ["caller", "util", "base", "child", "nobody"];
    let edges: Vec<Edge> = t.store.edges_out_of(&ids, &[]).expect("edges");
    let mut out: Vec<String> = edges
        .iter()
        .map(|e| {
            let by = e
                .metadata
                .as_ref()
                .and_then(|m| m.get("resolvedBy")?.as_str().map(String::from));
            format!("{} {} -> {} {:?}", e.kind.as_str(), e.source, e.target, by)
        })
        .collect();
    out.sort();
    out
}

pub(crate) mod integration {
    use super::*;

    pub(crate) const CASES: &[crate::Case] = &[
        ("rit_resolves_writes_parks_and_counts", || {
            let t = project();
            let (out, edges) = run(&t, 100);
            assert_eq!(
                edges,
                [
                    "calls caller -> util Some(\"exact-match\")",
                    "extends child -> base Some(\"exact-match\")",
                ]
            );
            assert_eq!(
                (out.stats.total, out.stats.resolved, out.stats.unresolved),
                (6, 4, 2)
            );
            assert_eq!(out.stats.by_method.values().sum::<usize>(), 4);
            assert_eq!(
                (out.edges, out.duplicate_edges, out.dropped_edges),
                (2, 1, 1)
            );
            // Every resolved row goes, the dropped edge's too (the fork deletes what resolved); the failures are parked.
            assert_eq!((out.deleted, out.parked), (4, 2));
            assert_eq!(out.counts.pending_references, 0);
            assert_eq!((out.counts.nodes, out.counts.edges), (4, 2));
        }),
        ("rit_one_reference_per_batch_gives_the_same_graph", || {
            let (wide, wide_edges) = run(&project(), 100);
            let (narrow, narrow_edges) = run(&project(), 1);
            assert_eq!(narrow_edges, wide_edges);
            assert_eq!(narrow, wide);
        }),
        ("rit_a_store_without_pending_references_writes_nothing", || {
            let t = crate::support::temp_store("store-driver-empty");
            let ctx = StoreContext::new(&t.store, t.root());
            let out = resolve_store_references(&resolve_store_parallel::store_writer(&t.store), &ctx, None, 10).expect("resolve");
            assert_eq!(out, StoreResolution::default());
        }),
    ];
}

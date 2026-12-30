// codechi:test rit
//! A 3-level callers traversal through `StoreGraph` over a few-thousand-node index, timed. The store lane measured
//! its own batched 3-level traversal at 0.57 ms (release, 200,000 nodes); this one runs the ported
//! `GraphTraverser::get_callers`, which reads one node's incoming edges per step as the fork's does.

use std::time::Instant;

use ::shared::Edge;
use ::shared::EdgeKind as E;
use ::shared::NodeKind as K;
use ::graph::graph::reader::GraphReader;
use ::graph::graph::traversal::GraphTraverser;

use super::index::written;
use super::project::{edge, file, node};

/// Nodes in the graph, in files of `PER_FILE`.
const NODES: usize = 3_000;
const PER_FILE: usize = 100;
/// Callers per callee in the tree under `n0`: 10 + 100 + 1,000 callers at depths 1, 2, 3.
const FAN: usize = 10;

#[test]
fn rit_three_level_callers_over_three_thousand_nodes() {
    let path_of = |i: usize| format!("src/f{}.rs", i / PER_FILE);
    let nodes: Vec<_> = (0..NODES)
        .map(|i| {
            node(
                &format!("n{i}"),
                K::Function,
                &format!("f{i}"),
                &path_of(i),
                (i % PER_FILE) as u32 + 1,
            )
        })
        .collect();
    // Node i (1..=1110) calls node (i - 1) / FAN: a tree of 1,110 callers under n0. The other nodes call each other
    // in a ring, so the index holds edges the traversal must not reach.
    let mut edges: Vec<Edge> = (1..=1_110)
        .map(|i| {
            edge(
                &format!("n{i}"),
                &format!("n{}", (i - 1) / FAN),
                E::Calls,
                Some(1),
            )
        })
        .collect();
    edges.extend((1_111..NODES).map(|i| {
        let next = if i + 1 == NODES { 1_111 } else { i + 1 };
        edge(&format!("n{i}"), &format!("n{next}"), E::Calls, Some(2))
    }));
    let files: Vec<_> = (0..NODES / PER_FILE)
        .map(|f| file(&format!("src/f{f}.rs")))
        .collect();
    let started = Instant::now();
    let (_dir, store) = written("timing", &nodes, &edges, &files);
    let wrote = started.elapsed();
    assert_eq!(store.node_count(), NODES);

    let traverser = GraphTraverser::new(&store);
    let started = Instant::now();
    let callers = traverser.get_callers("n0", 3);
    let walked = started.elapsed();
    assert_eq!(callers.len(), 1_110);
    assert!(store.take_error().is_none());
    eprintln!(
        "store_timing: wrote {NODES} nodes + {} edges in {wrote:?}; 3-level callers ({} found) in {walked:?}",
        edges.len(),
        callers.len()
    );
}

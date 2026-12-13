//! Callback-edge synthesis, the core: the pass driver `synthesize_callback_edges` with synthetic passes defined
//! here, `write_synthesized_edges`, the store-backed `StoreSynthesisGraph`, and the shared helpers `make_line_at`,
//! `enclosing_fn`, `is_manual_mock_path` and `is_manual_mock_hidden_from`. Every expected value is read off the fork
//! at 4fdda779: src/resolution/callback-synthesizer.ts (5471-5720, the driver), synth-utils.ts and
//! name-matcher.ts (2244-2257). No fork test covers the driver directly; these rest on its code.

use std::collections::BTreeSet;

use serde_json::{json, Map};
use ::resolve_synthesis_graph::{enclosing_fn, is_manual_mock_hidden_from, is_manual_mock_path, make_line_at, SynthPass, SynthesisGraph, MAX_CALLBACKS_PER_CHANNEL};
use ::resolve_synthesis::{synthesize_callback_edges, write_synthesized_edges};
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};

use crate::support::node;
use crate::support::synth_index::SynthIndex;

const APP: &str = "func prod() {}\nfunc helper() {}\n";

/// A production file, a Jest-style manual mock and a test suite, all Swift.
fn project() -> SynthIndex {
    SynthIndex::new(
        &[
            ("src/App.swift", APP),
            ("__mocks__/Api.swift", "func api() {}\n"),
            ("tests/AppTests.swift", "func testIt() {}\n"),
        ],
        false,
    )
}

fn id_of(graph: &dyn SynthesisGraph, name: &str) -> String {
    graph
        .nodes_by_name(name)
        .into_iter()
        .find(|n| n.kind == NodeKind::Function)
        .unwrap_or_else(|| panic!("a function {name}"))
        .id
}

fn tagged(source: &str, target: &str, tag: &str) -> Edge {
    let mut metadata = Map::new();
    metadata.insert("synthesizedBy".into(), json!(tag));
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: Some(metadata),
        line: None,
        column: None,
        provenance: Some(Provenance::Heuristic),
    }
}

fn tag(edge: &Edge) -> String {
    edge.metadata.as_ref().expect("metadata")["synthesizedBy"]
        .as_str()
        .expect("a tag")
        .to_string()
}

/// `(source at, target at, synthesizedBy)` of each edge.
fn rows(index: &SynthIndex, edges: &[Edge]) -> Vec<(String, String, String)> {
    index
        .pairs(edges)
        .into_iter()
        .zip(edges.iter().map(tag))
        .map(|((s, t), g)| (s, t, g))
        .collect()
}

fn row(source: &str, target: &str, tag: &str) -> (String, String, String) {
    (source.into(), target.into(), tag.into())
}

fn run(index: &SynthIndex, passes: &[SynthPass]) -> Vec<(String, String, String)> {
    let edges = synthesize_callback_edges(&index.graph(), &index.ctx(), passes);
    rows(index, &edges)
}

fn first_pass(graph: &dyn SynthesisGraph) -> Vec<Edge> {
    vec![tagged(&id_of(graph, "prod"), &id_of(graph, "helper"), "a")]
}

fn second_pass(graph: &dyn SynthesisGraph) -> Vec<Edge> {
    vec![
        tagged(&id_of(graph, "prod"), &id_of(graph, "helper"), "b"),
        tagged(&id_of(graph, "helper"), &id_of(graph, "prod"), "b"),
    ]
}

fn span(kind: NodeKind, name: &str, start: u32, end: u32) -> Node {
    Node {
        end_line: end,
        ..node(kind, name, name, "a.ts", start, false)
    }
}

fn enclosing(nodes: &[Node], line: u32) -> Option<&str> {
    enclosing_fn(nodes, line).map(|n| n.name.as_str())
}

pub(crate) mod passes;
pub(crate) mod callbacks;

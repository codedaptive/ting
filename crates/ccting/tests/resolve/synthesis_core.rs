// codechi:test rit
//! Callback-edge synthesis, the core: the pass driver `synthesize_callback_edges` with synthetic passes defined
//! here, `write_synthesized_edges`, the store-backed `StoreSynthesisGraph`, and the shared helpers `make_line_at`,
//! `enclosing_fn`, `is_manual_mock_path` and `is_manual_mock_hidden_from`. Every expected value is read off the fork
//! at 4fdda779: src/resolution/callback-synthesizer.ts (5471-5720, the driver), synth-utils.ts and
//! name-matcher.ts (2244-2257). No fork test covers the driver directly; these rest on its code.

use std::collections::BTreeSet;

use serde_json::{json, Map};
use ::resolve::synthesis::{
    enclosing_fn, is_manual_mock_hidden_from, is_manual_mock_path, make_line_at,
    synthesize_callback_edges, write_synthesized_edges, SynthPass, SynthesisGraph,
    MAX_CALLBACKS_PER_CHANNEL,
};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};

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

// callback-synthesizer.ts:5541-5542 (`langs`, `has`) and 5602-5605: a pass whose gate is false is never run.
#[test]
fn rit_a_pass_gated_on_an_absent_language_is_skipped() {
    let index = project();
    let passes = [
        SynthPass {
            name: "kotlinOnly",
            gate: |langs| langs.contains(&Language::Kotlin),
            run: |_, _| panic!("a gated-out pass never runs"),
        },
        SynthPass {
            name: "swiftOnly",
            gate: |langs| langs.contains(&Language::Swift),
            run: |g, _| vec![tagged(&id_of(g, "prod"), &id_of(g, "helper"), "swift")],
        },
    ];
    assert_eq!(
        run(&index, &passes),
        vec![row("src/App.swift:1", "src/App.swift:2", "swift")]
    );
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

// callback-synthesizer.ts:5699-5707: passEdges.flat() in REGISTRY order, keyed `source>target`, the first edge wins.
#[test]
fn rit_the_first_edge_per_source_and_target_in_registry_order_wins() {
    let index = project();
    let a = SynthPass {
        name: "a",
        gate: |_| true,
        run: |g, _| first_pass(g),
    };
    let b = SynthPass {
        name: "b",
        gate: |_| true,
        run: |g, _| second_pass(g),
    };
    let (a2, b2) = (
        SynthPass {
            name: a.name,
            gate: a.gate,
            run: a.run,
        },
        SynthPass {
            name: b.name,
            gate: b.gate,
            run: b.run,
        },
    );
    assert_eq!(
        run(&index, &[a, b]),
        vec![
            row("src/App.swift:1", "src/App.swift:2", "a"),
            row("src/App.swift:2", "src/App.swift:1", "b"),
        ]
    );
    assert_eq!(
        run(&index, &[b2, a2]),
        vec![
            row("src/App.swift:1", "src/App.swift:2", "b"),
            row("src/App.swift:2", "src/App.swift:1", "b"),
        ]
    );
}

// callback-synthesizer.ts:5692-5707 and 5463-5470 (`manualMockNodeIds`): an edge into a node of a `__mocks__/` file is
// dropped unless its source is test code, which a missing source counts as (`!source || isTestPath(...)`).
#[test]
fn rit_an_edge_into_a_manual_mock_is_kept_only_from_test_code() {
    let index = project();
    let passes = [SynthPass {
        name: "mocks",
        gate: |_| true,
        run: |g, _| {
            let api = id_of(g, "api");
            vec![
                tagged(&id_of(g, "prod"), &api, "m"),
                tagged(&id_of(g, "testIt"), &api, "m"),
                tagged("no-such-node", &api, "m"),
                tagged(&id_of(g, "prod"), &id_of(g, "helper"), "m"),
            ]
        },
    }];
    assert_eq!(
        run(&index, &passes),
        vec![
            row("tests/AppTests.swift:1", "__mocks__/Api.swift:1", "m"),
            row("?no-such-node", "__mocks__/Api.swift:1", "m"),
            row("src/App.swift:1", "src/App.swift:2", "m"),
        ]
    );
}

// callback-synthesizer.ts:5712-5719: chunks of 2000 through insertEdges, and the count is `merged.length`, not what
// was inserted; the store keeps one row per (source, target, kind, line, column).
#[test]
fn rit_writing_returns_the_edge_count_and_stores_a_duplicate_once() {
    let index = project();
    let graph = index.graph();
    let edge = tagged(&id_of(&graph, "prod"), &id_of(&graph, "helper"), "w");
    let written = write_synthesized_edges(index.store(), &[edge.clone(), edge.clone()], &[])
        .expect("write the edges");
    assert_eq!(written, 2);
    assert_eq!(index.synthesized(), vec![edge]);
}

#[test]
fn rit_writing_more_than_one_chunk_stores_every_edge() {
    let index = project();
    let graph = index.graph();
    let (prod, helper) = (id_of(&graph, "prod"), id_of(&graph, "helper"));
    let edges: Vec<Edge> = (1..=2001)
        .map(|line| Edge {
            line: Some(line),
            ..tagged(&prod, &helper, "w")
        })
        .collect();
    let written = write_synthesized_edges(index.store(), &edges, &[]).expect("write the edges");
    assert_eq!(written, 2001);
    assert_eq!(index.synthesized().len(), 2001);
}

// The fork's QueryBuilder reads: getNodesByKind (file_path, start_line, id), getOutgoingEdges / getIncomingEdges
// (kind, target or source, line, col), getNodeById, getNodesByName, and getDistinctFileLanguages (5541).
#[test]
fn rit_the_store_graph_reads_in_the_forks_order() {
    let index = SynthIndex::new(
        &[
            ("src/App.swift", APP),
            (
                "src/lib.rs",
                "pub struct S;\nimpl S {\n    pub fn go(&self) {}\n}\n",
            ),
        ],
        false,
    );
    let graph = index.graph();
    let store = index.store();
    let functions = graph.nodes_of_kind(NodeKind::Function);
    assert_eq!(
        functions,
        store.nodes_by_kind(NodeKind::Function).expect("read")
    );
    let order: Vec<(String, u32, String)> = functions
        .iter()
        .map(|n| (n.file_path.clone(), n.start_line, n.id.clone()))
        .collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert!(!order.is_empty());
    assert_eq!(order, sorted);

    let file = "file:src/App.swift";
    let prod = id_of(&graph, "prod");
    assert_eq!(
        graph.edges_out(file, &[EdgeKind::Contains]),
        store.edges_out(file, &[EdgeKind::Contains]).expect("read")
    );
    assert_eq!(graph.edges_out(file, &[EdgeKind::Contains]).len(), 2);
    assert_eq!(
        graph.edges_in(&prod, &[EdgeKind::Contains]),
        store.edges_in(&prod, &[EdgeKind::Contains]).expect("read")
    );
    assert!(graph.edges_out(file, &[EdgeKind::Calls]).is_empty());
    assert_eq!(
        graph.node_by_id(&prod),
        store.node_by_id(&prod).expect("read")
    );
    assert_eq!(graph.node_by_id("no-such-node"), None);
    assert_eq!(
        graph.nodes_by_name("go"),
        store.nodes_by_name("go").expect("read")
    );
    assert_eq!(
        graph.file_languages(),
        BTreeSet::from([Language::Rust, Language::Swift])
    );
    assert!(graph.take_error().is_none());
}

#[test]
fn the_per_channel_cap_is_forty() {
    // callback-synthesizer.ts:57.
    assert_eq!(MAX_CALLBACKS_PER_CHANNEL, 40);
}

// synth-utils.ts:19-36 makeLineAt: `baseLine` plus the newlines strictly before `idx`.
#[test]
fn make_line_at_counts_the_newlines_before_an_index() {
    let line_at = make_line_at("a\nbc\n\nd", 10);
    assert_eq!(line_at(0), 10);
    assert_eq!(line_at(1), 10);
    assert_eq!(line_at(2), 11);
    assert_eq!(line_at(5), 12);
    assert_eq!(line_at(6), 13);
    assert_eq!(line_at(100), 13);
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

// synth-utils.ts:39-49 enclosingFn and FN_KINDS (:9: method, function, component): the latest-starting encloser
// wins, `>=` so a later node with the same start replaces an earlier one.
#[test]
fn enclosing_fn_picks_the_latest_starting_function_kind() {
    let nodes = [
        span(NodeKind::Class, "Owner", 1, 20),
        span(NodeKind::Method, "outer", 2, 10),
        span(NodeKind::Function, "inner", 4, 6),
        span(NodeKind::Component, "View", 12, 14),
        span(NodeKind::Variable, "value", 15, 15),
    ];
    assert_eq!(enclosing(&nodes, 5), Some("inner"));
    assert_eq!(enclosing(&nodes, 8), Some("outer"));
    assert_eq!(enclosing(&nodes, 13), Some("View"));
    assert_eq!(enclosing(&nodes, 15), None);
    assert_eq!(enclosing(&nodes, 25), None);

    let tied = [
        span(NodeKind::Method, "first", 3, 5),
        span(NodeKind::Method, "second", 3, 7),
    ];
    assert_eq!(enclosing(&tied, 4), Some("second"));
    let reversed = [tied[1].clone(), tied[0].clone()];
    assert_eq!(enclosing(&reversed, 4), Some("first"));
}

// name-matcher.ts:2244-2246: a `__mocks__/` directory anywhere, after `\` -> `/` and lowercasing.
#[test]
fn a_manual_mock_path_is_a_file_under_mocks() {
    assert!(is_manual_mock_path("src/__mocks__/api.ts"));
    assert!(is_manual_mock_path("__mocks__/api.ts"));
    assert!(is_manual_mock_path("src\\__MOCKS__\\Api.ts"));
    assert!(!is_manual_mock_path("src/mocks/api.ts"));
    assert!(!is_manual_mock_path("src/__mocks__"));
    assert!(!is_manual_mock_path("src/not__mocks__/api.ts"));
}

// name-matcher.ts:2255-2257: hidden when the candidate is a manual mock and the referrer is not test code.
#[test]
fn a_manual_mock_is_hidden_only_from_production_code() {
    assert!(is_manual_mock_hidden_from(
        "src/__mocks__/api.ts",
        "src/app.ts"
    ));
    assert!(!is_manual_mock_hidden_from(
        "src/__mocks__/api.ts",
        "src/app.test.ts"
    ));
    assert!(!is_manual_mock_hidden_from("src/api.ts", "src/app.ts"));
}

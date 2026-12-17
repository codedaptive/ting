// codechi:test rit
//! `GraphReader` for `StoreGraph`: every read over a real index equals `InMemoryGraph`'s over the same rows, order
//! included; the reads the store does not have yet give their neutral result.

use ::shared::Edge;
use ::shared::EdgeKind as E;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind as K;
use crate::graph::reader::GraphReader;
use crate::graph::reader::InMemoryGraph;
use crate::graph::test_support::edge;
use crate::graph::test_support::file;
use crate::graph::test_support::graph_fixture_rows;
use crate::graph::test_support::node;

use super::test_index::TestIndex;

/// The graph.test.ts rows plus COBOL copybook includes and file nodes, and parallel edges that differ only in
/// line and column.
fn rows() -> (Vec<Node>, Vec<Edge>, Vec<FileRecord>) {
    let (mut nodes, mut edges, mut files) = graph_fixture_rows();
    let cob = Language::Cobol;
    nodes.extend([
        node("cob:inc2", K::Import, "CUSTREC", "CUSTREC", "b.cbl", cob, 7),
        node("cob:inc1", K::Import, "custrec", "custrec", "a.cbl", cob, 3),
        node("cob:inc0", K::Import, "CustRec", "CustRec", "a.cbl", cob, 3),
        node(
            "cob:file",
            K::File,
            "CUSTREC.cpy",
            "CUSTREC.cpy",
            "CUSTREC.cpy",
            cob,
            1,
        ),
    ]);
    let at = |line, column| Edge {
        column,
        ..edge("fn:main", "fn:doubleValue", E::Calls, line)
    };
    edges.extend([at(Some(9), Some(4)), at(None, None), at(Some(9), None)]);
    files.push(file("a.cbl", cob));
    // The store writes a flag as 1 or 0 and reads `== 1` (the fork's convention), so an absent flag reads back
    // `Some(false)`, a file's `generated` included; the in-memory graph gets the flags as the store gives them back.
    for n in &mut nodes {
        for flag in [
            &mut n.is_exported,
            &mut n.is_async,
            &mut n.is_static,
            &mut n.is_abstract,
        ] {
            flag.get_or_insert(false);
        }
    }
    for f in &mut files {
        f.generated.get_or_insert(false);
    }
    (nodes, edges, files)
}

fn both(label: &str) -> (TestIndex, InMemoryGraph) {
    let (nodes, edges, files) = rows();
    let index = TestIndex::new(label, &nodes, &edges, &files);
    (index, InMemoryGraph::new(nodes, edges, files))
}

#[test]
fn rit_single_node_and_edge_reads_match_the_in_memory_reader() {
    let (index, memory) = both("single");
    let store = &index.graph;
    for id in [
        "fn:main",
        "class:DerivedClass",
        "method:BaseClass.getValue",
        "missing",
    ] {
        assert_eq!(store.node_by_id(id), memory.node_by_id(id), "{id}");
        for kinds in [&[][..], &[E::Calls][..], &[E::Contains, E::Extends][..]] {
            assert_eq!(
                store.outgoing_edges(id, kinds),
                memory.outgoing_edges(id, kinds)
            );
            assert_eq!(
                store.incoming_edges(id, kinds),
                memory.incoming_edges(id, kinds)
            );
        }
    }
    let ids: Vec<String> = ["fn:main", "missing", "fn:main", "file:base"]
        .map(String::from)
        .into();
    assert_eq!(store.nodes_by_ids(&ids), memory.nodes_by_ids(&ids));
}

#[test]
fn rit_batch_edges_come_in_the_in_memory_order() {
    let (index, memory) = both("batch");
    let store = &index.graph;
    let ids: Vec<String> = [
        "fn:main",
        "class:DerivedClass",
        "fn:main",
        "file:utils",
        "missing",
    ]
    .map(String::from)
    .into();
    for kinds in [&[][..], &[E::Calls, E::Extends][..]] {
        assert_eq!(
            store.outgoing_edges_from(&ids, kinds),
            memory.outgoing_edges_from(&ids, kinds)
        );
        assert_eq!(
            store.incoming_edges_to(&ids, kinds),
            memory.incoming_edges_to(&ids, kinds)
        );
    }
    assert!(store.outgoing_edges_from(&[], &[]).is_empty());
}

#[test]
fn rit_node_lists_files_and_counts_match_the_in_memory_reader() {
    let (index, memory) = both("lists");
    let store = &index.graph;
    for path in ["src/main.ts", "src/derived.ts", "a.cbl", "none.ts"] {
        assert_eq!(
            store.nodes_by_file(path),
            memory.nodes_by_file(path),
            "{path}"
        );
        assert_eq!(
            store.dependency_file_paths(path),
            memory.dependency_file_paths(path)
        );
        assert_eq!(
            store.dependent_file_paths(path),
            memory.dependent_file_paths(path)
        );
    }
    for name in ["constructor", "print", "main", "none"] {
        assert_eq!(
            store.nodes_by_name(name),
            memory.nodes_by_name(name),
            "{name}"
        );
    }
    assert_eq!(store.all_files(), memory.all_files());
    for language in [Language::Typescript, Language::Cobol, Language::Rust] {
        assert_eq!(
            store.has_files_of_language(language),
            memory.has_files_of_language(language)
        );
    }
    assert_eq!(store.node_count(), memory.node_count());
    assert_eq!(store.edge_count(), memory.edge_count());
    for kind in [K::Function, K::Method, K::Import, K::Enum] {
        assert_eq!(
            store.node_count_by_kind(kind),
            memory.node_count_by_kind(kind)
        );
    }
    for kind in [E::Calls, E::Contains, E::Extends, E::Overrides] {
        assert_eq!(
            store.edge_count_by_kind(kind),
            memory.edge_count_by_kind(kind)
        );
    }
}

#[test]
fn rit_cobol_includes_ignore_ascii_case_in_file_order_up_to_the_limit() {
    let (index, memory) = both("cobol-includes");
    let store = &index.graph;
    for limit in [0, 2, 200] {
        let got = store.cobol_includes_by_member("CustRec", limit);
        assert_eq!(
            got,
            memory.cobol_includes_by_member("CustRec", limit),
            "{limit}"
        );
    }
    let ids: Vec<String> = store
        .cobol_includes_by_member("custREC", 200)
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, ["cob:inc0", "cob:inc1", "cob:inc2"]);
}

#[test]
fn rit_nodes_by_kind_is_every_node_of_the_kind_by_file_line_id() {
    let (index, memory) = both("by-kind");
    for kind in [K::Function, K::Method, K::Import, K::File, K::Enum] {
        assert_eq!(
            index.graph.nodes_by_kind(kind),
            memory.nodes_by_kind(kind),
            "{kind}"
        );
    }
    assert!(!index.graph.nodes_by_kind(K::Function).is_empty());
    assert!(index.graph.take_error().is_none());
}

#[test]
fn rit_cobol_files_by_stem_is_the_cobol_file_nodes_whose_lowered_name_starts_stem_dot() {
    let (index, memory) = both("by-stem");
    for stem in ["custrec", "CUSTREC", "cust", "none"] {
        assert_eq!(
            index.graph.cobol_files_by_stem(stem),
            memory.cobol_files_by_stem(stem),
            "{stem}"
        );
    }
    assert_eq!(index.graph.cobol_files_by_stem("custrec").len(), 1);
    assert!(index.graph.take_error().is_none());
}

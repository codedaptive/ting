//! `StoreGraph` over a real index gives what `InMemoryGraph` gives over the same rows: every read, element for
//! element and in order, and the graph algorithms built on them (traversal, queries, type hierarchy), including the
//! ones that read nodes by kind (`find_by_qualified_name`, `get_filtered_subgraph`). The COBOL reads
//! (`cobol_files_by_stem`) are compared in `crates/graph/src/graph/store_reader`'s unit tests: this project has no COBOL.

use ::shared::test_support::TempDir;
use ::shared_model::EdgeKind as E;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::graph_queries::GraphQueryManager;
use ::graph_reader::GraphReader;
use graph_memory::InMemoryGraph;
use ::graph_store::StoreGraph;
use ::graph_traversal::GraphTraverser;
use ::graph_traversal::TraversalDirection;
use ::graph_traversal::TraversalOptions;
use ::graph_hierarchy::build_type_hierarchy;

use crate::index::written;
use crate::project::project;

fn both(label: &str) -> (TempDir, StoreGraph, InMemoryGraph, Vec<String>) {
    let (nodes, edges, files) = project();
    let (dir, store) = written(label, &nodes, &edges, &files);
    let mut ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
    ids.push("unstored".into());
    (dir, store, InMemoryGraph::new(nodes, edges, files), ids)
}

fn rit_every_read_matches_the_in_memory_graph() {
    let (_dir, store, memory, ids) = both("parity-reads");
    let kind_sets = [
        &[][..],
        &[E::Calls][..],
        &[E::Implements, E::Overrides, E::Contains][..],
    ];
    for id in &ids {
        assert_eq!(store.node_by_id(id), memory.node_by_id(id), "{id}");
        for kinds in kind_sets {
            assert_eq!(
                store.outgoing_edges(id, kinds),
                memory.outgoing_edges(id, kinds),
                "{id}"
            );
            assert_eq!(
                store.incoming_edges(id, kinds),
                memory.incoming_edges(id, kinds),
                "{id}"
            );
        }
    }
    assert_eq!(store.nodes_by_ids(&ids), memory.nodes_by_ids(&ids));
    let mut repeated = ids.clone();
    repeated.reverse();
    repeated.extend(ids.iter().take(4).cloned());
    for kinds in kind_sets {
        assert_eq!(
            store.outgoing_edges_from(&repeated, kinds),
            memory.outgoing_edges_from(&repeated, kinds)
        );
        assert_eq!(
            store.incoming_edges_to(&repeated, kinds),
            memory.incoming_edges_to(&repeated, kinds)
        );
    }
    for file in memory.all_files() {
        let path = file.path.as_str();
        assert_eq!(
            store.nodes_by_file(path),
            memory.nodes_by_file(path),
            "{path}"
        );
        assert_eq!(
            store.dependency_file_paths(path),
            memory.dependency_file_paths(path),
            "{path}"
        );
        assert_eq!(
            store.dependent_file_paths(path),
            memory.dependent_file_paths(path),
            "{path}"
        );
    }
    for name in ["area", "render", "Shape", "nothing"] {
        assert_eq!(
            store.nodes_by_name(name),
            memory.nodes_by_name(name),
            "{name}"
        );
    }
    assert_eq!(store.all_files(), memory.all_files());
    assert_eq!(
        (store.node_count(), store.edge_count()),
        (memory.node_count(), memory.edge_count())
    );
    for kind in NodeKind::ALL {
        assert_eq!(
            store.node_count_by_kind(*kind),
            memory.node_count_by_kind(*kind),
            "{kind}"
        );
    }
    for kind in E::ALL {
        assert_eq!(
            store.edge_count_by_kind(*kind),
            memory.edge_count_by_kind(*kind),
            "{kind}"
        );
    }
    for language in Language::ALL {
        assert_eq!(
            store.has_files_of_language(*language),
            memory.has_files_of_language(*language)
        );
    }
    assert!(store.take_error().is_none());
}

mod traversal;
use traversal::*;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        rit_every_read_matches_the_in_memory_graph,
        rit_traversals_match_the_in_memory_graph,
        rit_queries_and_the_type_hierarchy_match_the_in_memory_graph,
    );
}

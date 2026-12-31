// codechi:test rit
//! `StoreGraph` over a real index gives what `InMemoryGraph` gives over the same rows: every read, element for
//! element and in order, and the graph algorithms built on them (traversal, queries, type hierarchy), including the
//! ones that read nodes by kind (`find_by_qualified_name`, `get_filtered_subgraph`). The COBOL reads
//! (`cobol_files_by_stem`) are compared in `crates/graph/src/graph/store_reader`'s unit tests: this project has no COBOL.

use ::shared::test_support::TempDir;
use ::shared::EdgeKind as E;
use ::shared::Language;
use ::shared::NodeKind;
use ::graph::graph::queries::GraphQueryManager;
use ::graph::graph::reader::GraphReader;
use ::graph::graph::reader::InMemoryGraph;
use ::graph::graph::store_reader::StoreGraph;
use ::graph::graph::traversal::GraphTraverser;
use ::graph::graph::traversal::TraversalDirection;
use ::graph::graph::traversal::TraversalOptions;
use ::graph::graph::type_hierarchy::build_type_hierarchy;

use crate::index::written;
use crate::project::project;

fn both(label: &str) -> (TempDir, StoreGraph, InMemoryGraph, Vec<String>) {
    let (nodes, edges, files) = project();
    let (dir, store) = written(label, &nodes, &edges, &files);
    let mut ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
    ids.push("unstored".into());
    (dir, store, InMemoryGraph::new(nodes, edges, files), ids)
}

#[test]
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

#[test]
fn rit_traversals_match_the_in_memory_graph() {
    let (_dir, store, memory, ids) = both("parity-traversal");
    let (on_store, in_memory) = (GraphTraverser::new(&store), GraphTraverser::new(&memory));
    for id in &ids {
        for depth in 1..=3 {
            assert_eq!(
                on_store.get_callers(id, depth),
                in_memory.get_callers(id, depth),
                "{id} {depth}"
            );
            assert_eq!(
                on_store.get_callees(id, depth),
                in_memory.get_callees(id, depth),
                "{id} {depth}"
            );
            assert_eq!(
                on_store.get_impact_radius(id, depth),
                in_memory.get_impact_radius(id, depth)
            );
            assert_eq!(
                on_store.get_call_graph(id, depth),
                in_memory.get_call_graph(id, depth)
            );
        }
        assert_eq!(on_store.find_usages(id), in_memory.find_usages(id), "{id}");
        assert_eq!(
            on_store.get_type_hierarchy(id),
            in_memory.get_type_hierarchy(id),
            "{id}"
        );
        assert_eq!(
            on_store.get_ancestors(id),
            in_memory.get_ancestors(id),
            "{id}"
        );
        assert_eq!(
            on_store.get_children(id),
            in_memory.get_children(id),
            "{id}"
        );
        for direction in [
            TraversalDirection::Outgoing,
            TraversalDirection::Incoming,
            TraversalDirection::Both,
        ] {
            let opts = TraversalOptions {
                direction,
                ..TraversalOptions::default()
            };
            assert_eq!(
                on_store.traverse_bfs(id, &opts),
                in_memory.traverse_bfs(id, &opts),
                "{id}"
            );
            assert_eq!(
                on_store.traverse_dfs(id, &opts),
                in_memory.traverse_dfs(id, &opts),
                "{id}"
            );
        }
    }
    let path = on_store.find_path("main", "Circle::area", &[]);
    assert_eq!(path, in_memory.find_path("main", "Circle::area", &[]));
    assert!(path.is_some());
    let callers = on_store.get_callers("Circle::area", 3);
    let names: Vec<&str> = callers.iter().map(|c| c.node.id.as_str()).collect();
    assert_eq!(names, ["render", "draw_all", "main"]);
}

#[test]
fn rit_queries_and_the_type_hierarchy_match_the_in_memory_graph() {
    let (_dir, store, memory, ids) = both("parity-queries");
    let (on_store, in_memory) = (
        GraphQueryManager::new(&store),
        GraphQueryManager::new(&memory),
    );
    for id in &ids {
        assert_eq!(on_store.get_context(id), in_memory.get_context(id), "{id}");
        assert_eq!(
            on_store.get_node_metrics(id),
            in_memory.get_node_metrics(id),
            "{id}"
        );
    }
    for file in memory.all_files() {
        let path = file.path.as_str();
        assert_eq!(
            on_store.get_file_dependencies(path),
            in_memory.get_file_dependencies(path)
        );
        assert_eq!(
            on_store.get_file_dependents(path),
            in_memory.get_file_dependents(path)
        );
        assert_eq!(
            on_store.get_exported_symbols(path),
            in_memory.get_exported_symbols(path)
        );
    }
    assert_eq!(
        on_store.find_circular_dependencies(),
        in_memory.find_circular_dependencies()
    );
    assert_eq!(
        on_store.get_module_structure(),
        in_memory.get_module_structure()
    );
    for pattern in ["*area", "src/render.rs::*", "src/*.rs::helper", "nothing*"] {
        assert_eq!(
            on_store.find_by_qualified_name(pattern),
            in_memory.find_by_qualified_name(pattern),
            "{pattern}"
        );
    }
    assert_eq!(on_store.find_by_qualified_name("*area").len(), 3);
    let in_render = |n: &::shared::Node| n.file_path == "src/render.rs";
    for include_edges in [false, true] {
        assert_eq!(
            on_store.get_filtered_subgraph(&in_render, include_edges),
            in_memory.get_filtered_subgraph(&in_render, include_edges)
        );
    }
    assert!(store.take_error().is_none());
    let shape = memory.node_by_id("Shape").expect("the trait");
    let hierarchy = build_type_hierarchy(&store, &shape, true);
    assert_eq!(hierarchy, build_type_hierarchy(&memory, &shape, true));
    assert!(hierarchy.is_some());
}

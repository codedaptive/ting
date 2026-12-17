use super::*;

pub(super) fn rit_traversals_match_the_in_memory_graph() {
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

pub(super) fn rit_queries_and_the_type_hierarchy_match_the_in_memory_graph() {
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
    let in_render = |n: &::shared_model::Node| n.file_path == "src/render.rs";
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


use graph_reader::contracts::fixture::graph_fixture;
use graph_queries::GraphQueryManager;

#[test]
fn returns_the_context_of_a_node() {
    let g = graph_fixture(graph_memory::InMemoryGraph::new);
    let ctx = GraphQueryManager::new(&g).get_context("class:DerivedClass").unwrap();
    assert_eq!(ctx.focal.id, "class:DerivedClass");
    let ids = |v: &[::shared_model::Node]| v.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&ctx.ancestors), ["file:derived"]);
    assert_eq!(ctx.children.len(), 4);
    let inc: Vec<String> = ctx.incoming_refs.iter().map(|r| format!("{}<{}", r.edge.kind, r.node.id)).collect();
    assert_eq!(inc, ["instantiates<fn:main"]);
    let out: Vec<String> = ctx.outgoing_refs.iter().map(|r| format!("{}>{}", r.edge.kind, r.node.id)).collect();
    assert_eq!(out, ["extends>class:BaseClass", "implements>iface:Printable"]);
    assert!(ctx.types.is_empty());
    assert_eq!(ids(&ctx.imports), ["import:derived.base"]);
}

#[test]
fn errs_for_a_missing_node() {
    let g = graph_fixture(graph_memory::InMemoryGraph::new);
    let err = GraphQueryManager::new(&g).get_context("non-existent-id").unwrap_err();
    assert!(err.contains("Node not found"));
}

fn names(pattern: &str) -> Vec<String> {
    let g = graph_fixture(graph_memory::InMemoryGraph::new);
    GraphQueryManager::new(&g).find_by_qualified_name(pattern).into_iter().map(|n| n.id).collect()
}

#[test]
fn matches_wildcards_kind_by_kind() {
    // Classes before methods, whatever the file order; within a kind, file then line.
    assert_eq!(
        names("*Class*"),
        [
            "class:BaseClass",
            "class:DerivedClass",
            "method:BaseClass.constructor",
            "method:BaseClass.getValue",
            "method:DerivedClass.constructor",
            "method:DerivedClass.print",
            "method:DerivedClass.getName"
        ]
    );
    assert_eq!(names("?ainClass"), Vec::<String>::new());
    assert_eq!(names("main"), ["fn:main"]);
    assert_eq!(names("DerivedClass::get?ame"), ["method:DerivedClass.getName"]);
}

#[test]
fn every_other_character_is_literal() {
    assert!(names("Base.lass").is_empty());
    assert!(names("Printable(").is_empty());
}

#[test]
fn keeps_the_filtered_nodes_and_the_edges_between_them() {
    let g = graph_fixture(graph_memory::InMemoryGraph::new);
    let q = GraphQueryManager::new(&g);
    let sub = q.get_filtered_subgraph(&|n| n.file_path == "src/utils.ts", true);
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["file:utils", "fn:formatValue", "fn:processValue", "fn:doubleValue", "fn:unusedHelper"]);
    assert_eq!(sub.edges.len(), 5);
    assert!(sub.roots.is_empty());
    assert!(q.get_filtered_subgraph(&|n| n.file_path == "src/utils.ts", false).edges.is_empty());
}

// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::gather;
use super::add_explore_glue::add_explore_glue;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::project::test_project::node;
use ::tool_support::project::test_project::TestProject;

fn func(id: &str, path: &str) -> Node {
    node(id, NodeKind::Function, path, Language::Typescript)
}

fn calls(source: &str, target: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

#[test]
fn rit_same_file_callers_then_callees_of_a_root_join_but_their_neighbours_and_other_files_do_not() {
    let nodes = [
        func("r", "src/a.ts"),
        func("c1", "src/a.ts"),
        func("e1", "src/a.ts"),
        func("x1", "src/b.ts"),
        func("c2", "src/a.ts"),
    ];
    let edges = [
        calls("c1", "r"),
        calls("r", "e1"),
        calls("x1", "r"),
        calls("c2", "c1"),
    ];
    let fixture = TestProject::with_rows("glue-order", &nodes, &edges, &[], false);
    let mut g = gather();
    g.subgraph.insert(nodes[0].clone());
    g.subgraph.roots = vec!["r".into()];
    add_explore_glue(&fixture.open(), &mut g);
    let ids: Vec<&str> = g.subgraph.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["r", "c1", "e1"]);
    let mut glue: Vec<&str> = g.glue_ids.iter().map(String::as_str).collect();
    glue.sort();
    assert_eq!(glue, ["c1", "e1"]);
}

#[test]
fn rit_glue_stops_at_sixty_nodes_even_when_more_same_file_neighbours_exist() {
    let mut nodes = vec![func("r", "src/a.ts")];
    let mut edges = Vec::new();
    for i in 0..62 {
        let id = format!("k{i}");
        nodes.push(func(&id, "src/a.ts"));
        edges.push(calls(&id, "r"));
    }
    let fixture = TestProject::with_rows("glue-cap", &nodes, &edges, &[], false);
    let mut g = gather();
    g.subgraph.insert(nodes[0].clone());
    g.subgraph.roots = vec!["r".into()];
    add_explore_glue(&fixture.open(), &mut g);
    assert_eq!(g.glue_ids.len(), 60);
    assert_eq!(g.subgraph.nodes().len(), 61);
}

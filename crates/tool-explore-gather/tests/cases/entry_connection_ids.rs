use shared::{EdgeKind, NodeKind};
use tool_explore_gather::*;
use tool_support_arguments::test_graph::{edge, symbol};
use tool_support_project::test_project::TestProject;
#[test]
fn type_only_references_are_not_execution_neighbors() {
    let fixture = TestProject::new("connection", &[], false);
    let mut g = gather_explore(&fixture.open(), "", 4, None).unwrap();
    let sym = |name: &str, line, end| {
        let mut n = symbol(name, NodeKind::Function, name, "a.rs", line);
        n.end_line = end;
        n
    };
    let mut a = sym("A", 1, 2);
    a.kind = NodeKind::Class;
    let mut b = sym("B", 3, 4);
    b.kind = NodeKind::Interface;
    g.subgraph.insert(a);
    g.subgraph.insert(b);
    g.subgraph.insert(sym("run", 5, 6));
    g.named_ids.insert("A".into());
    g.subgraph.edges = vec![edge("A", "B", EdgeKind::References), edge("A", "run", EdgeKind::Calls)];
    assert_eq!(entry_connection_ids(&g), std::collections::HashSet::from(["run".into()]));
}

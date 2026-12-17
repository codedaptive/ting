use shared_model::{EdgeKind, NodeKind};
use tool_explore_gather::*;
use graph_reader::contracts::rows::edge;
use shared_model::fixtures::node;
use shared_model::Language;
#[test]
fn type_only_references_are_not_execution_neighbors() {
    let fixture = project_fake::FakeProject::new("/fixture");
    let mut g = gather_explore(&fixture, "", 4, None).unwrap();
    let sym = |name: &str, line, end| {
        let mut n = node(name, NodeKind::Function, name, name, "a.rs", Language::Rust, line);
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
    g.subgraph.edges = vec![edge("A", "B", EdgeKind::References, None), edge("A", "run", EdgeKind::Calls, None)];
    assert_eq!(entry_connection_ids(&g), std::collections::HashSet::from(["run".into()]));
}

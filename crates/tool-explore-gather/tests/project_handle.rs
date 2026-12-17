use project_fake::FakeProject;

#[test]
fn method_without_an_owner_is_not_an_interface_member() {
    let project = FakeProject::new("/fixture");
    let mut node = search_api::contracts::definition();
    node.kind = shared_model::NodeKind::Method;
    assert!(!tool_explore_gather::is_interface_owned_member(&project, &node));
}

#[test]
fn only_interface_containment_marks_a_method_as_a_signature() {
    use graph_reader::contracts::rows::{edge, t_node};
    use shared_model::{EdgeKind, NodeKind};
    let member = t_node("run", NodeKind::Method);
    for (kind, relation, expected) in [
        (NodeKind::Interface, EdgeKind::Contains, true),
        (NodeKind::Interface, EdgeKind::References, false),
        (NodeKind::Class, EdgeKind::Contains, false),
    ] {
        let project = FakeProject::with_rows("/fixture", &graph_data::StoreBatch {
            nodes: &[t_node("Owner", kind), member.clone()],
            edges: &[edge("Owner", "run", relation, None)],
            ..Default::default()
        }).unwrap();
        assert_eq!(tool_explore_gather::is_interface_owned_member(&project, &member), expected);
    }
}

#[test]
fn tokens_keep_first_occurrences_and_stop_at_sixteen() {
    use tool_explore_gather::explore_query_tokens;
    let mut query = "ab Alpha.rs,Alpha [Widget::run] a/b ".to_string();
    for i in 0..20 {
        query.push_str(&format!("item{i} "));
    }
    let tokens = explore_query_tokens(&query).unwrap();
    assert_eq!(&tokens[..2], ["Alpha", "Widget::run"]);
    assert_eq!(tokens.len(), 16);
    assert_eq!(tokens[15], "item13");
}

use shared_model::NodeKind;
use tool_support_focus::split_by_focus;

#[test]
fn partitions_stably_without_losing_outside_nodes() {
    let nodes = [
        shared_model::fixtures::node("a", NodeKind::Function, "a", "a", "src/a.rs", shared_model::Language::Rust, 1),
        shared_model::fixtures::node("b", NodeKind::Function, "b", "b", "lib/b.rs", shared_model::Language::Rust, 2),
        shared_model::fixtures::node("c", NodeKind::Function, "c", "c", "src/c.rs", shared_model::Language::Rust, 3),
    ];
    let (inside, outside) = split_by_focus(&nodes, Some(&["src".into()]));
    assert_eq!(inside.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["a", "c"]);
    assert_eq!(outside[0].id, "b");
    assert_eq!(split_by_focus(&nodes, None), (nodes.to_vec(), vec![]));
    assert_eq!(split_by_focus(&nodes, Some(&[])), (vec![], nodes.to_vec()));
}

use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::project_fake::test_graph::graph_project;
use ::project_fake::test_graph::symbol;

use tool_node_details::node_code;

#[test]
fn the_lines_of_the_node_are_read_from_disk() {
    let node = Node {
        end_line: 3,
        ..symbol("a", NodeKind::Function, "area", "src/lib.rs", 2)
    };
    let project = graph_project("node-code", std::slice::from_ref(&node), &[]);
    project.sources.overwrite(
        &project.root.join("src/lib.rs"),
        "use x;\nfn area() {\n}\nfn other() {}\n",
        2,
    ).unwrap();
    assert_eq!(
        node_code(&project, &node).as_deref(),
        Some("fn area() {\n}")
    );
    let past_the_end = Node {
        start_line: 4,
        end_line: 40,
        ..node.clone()
    };
    assert_eq!(
        node_code(&project, &past_the_end).as_deref(),
        Some("fn other() {}\n")
    );
    let missing = Node {
        file_path: "src/gone.rs".into(),
        ..node
    };
    assert_eq!(node_code(&project, &missing), None);
}

#[test]
fn a_configuration_key_is_its_key_and_never_its_value() {
    let key = Node {
        language: Language::Yaml,
        ..symbol("k", NodeKind::Constant, "db.password", "app.yaml", 1)
    };
    let project = graph_project("node-code-config", std::slice::from_ref(&key), &[]);
    project.sources.overwrite(
        &project.root.join("app.yaml"),
        "db:\n  password: hunter2\n",
        2,
    ).unwrap();
    assert_eq!(
        node_code(&project, &key).as_deref(),
        Some("db.password")
    );
}

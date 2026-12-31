// codechi:test rit
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::graph_project;
use ::tool_support::handlers::test_graph::symbol;

use super::node_code::node_code;

#[test]
fn the_lines_of_a_folder_without_a_chain_are_read_from_disk() {
    let node = Node {
        end_line: 3,
        ..symbol("a", NodeKind::Function, "area", "src/lib.rs", 2)
    };
    let project = graph_project("node-code", std::slice::from_ref(&node), &[]);
    std::fs::create_dir_all(project.root().join("src")).unwrap();
    std::fs::write(
        project.root().join("src/lib.rs"),
        "use x;\nfn area() {\n}\nfn other() {}\n",
    )
    .unwrap();
    assert_eq!(
        node_code(&project.open(), &node).as_deref(),
        Some("fn area() {\n}")
    );
    let past_the_end = Node {
        start_line: 4,
        end_line: 40,
        ..node.clone()
    };
    assert_eq!(
        node_code(&project.open(), &past_the_end).as_deref(),
        Some("fn other() {}\n")
    );
    let missing = Node {
        file_path: "src/gone.rs".into(),
        ..node
    };
    assert_eq!(node_code(&project.open(), &missing), None);
}

#[test]
fn node_code_reads_the_project_file_source() {
    use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
    use std::sync::Arc;

    for (text, expected) in [("use x;\nfn area() {\n}\n", "fn area() {\n}")] {
        let node = Node { end_line: 3, ..symbol("a", NodeKind::Function, "area", "src/lib.rs", 2) };
        let fixture = graph_project("node-code-memory", std::slice::from_ref(&node), &[]);
        let files = FileSourceFixture {
            files: vec![("src/lib.rs".into(), text.as_bytes().to_vec())],
            links: vec![], dirs: vec![], others: vec![], unnamed: vec![], unnamed_links: vec![],
        };
        let source = MemoryFileSource::from_fixture(fixture.root(), &files, Some(1_000), false);
        let project = fixture.open().with_file_source(Arc::new(source));
        assert_eq!(node_code(&project, &node).as_deref(), Some(expected));
    }
}

#[test]
fn a_configuration_key_is_its_key_and_never_its_value() {
    let key = Node {
        language: Language::Yaml,
        ..symbol("k", NodeKind::Constant, "db.password", "app.yaml", 1)
    };
    let project = graph_project("node-code-config", std::slice::from_ref(&key), &[]);
    std::fs::write(
        project.root().join("app.yaml"),
        "db:\n  password: hunter2\n",
    )
    .unwrap();
    assert_eq!(
        node_code(&project.open(), &key).as_deref(),
        Some("db.password")
    );
}

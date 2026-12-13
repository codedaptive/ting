use graph_data::{dominant_file, node_search_tokens, useful_file};
use shared_model::{Language, Node, NodeKind};

#[test]
fn useful_paths() {
    assert!(useful_file("src/lib.rs", false));
    assert!(useful_file("src/__test__", false));
    assert!(!useful_file("src/lib.rs", true));
    for path in ["x.generated.rs", "tests/foo.rs", "examples/lib.rs", "src/__TeSt__/lib.rs"] {
        assert!(!useful_file(path, false), "{path}");
    }
}

#[test]
fn winner_and_runner_up() {
    assert_eq!(dominant_file([]), None);
    assert_eq!(dominant_file([("a", 19)]), None);
    let only = dominant_file([("a", 20)]).unwrap();
    assert_eq!((only.file_path.as_str(), only.edge_count, only.next_edge_count), ("a", 20, 0));
    assert_eq!(dominant_file([("a", 21), ("b", 3), ("c", 2)]).unwrap().next_edge_count, 3);
}

#[test]
fn search_columns_are_separate() {
    let mut n = Node {
        id: "A".into(),
        name: "Name".into(),
        qualified_name: "A::Name".into(),
        kind: NodeKind::Class,
        file_path: "omitted".into(),
        language: Language::Rust,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 0,
        updated_at: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
    };
    assert_eq!(node_search_tokens(&n), ["a", "name", "a", "name"]);
    n.docstring = Some("A note".into());
    n.signature = Some("Name()".into());
    assert_eq!(node_search_tokens(&n), ["a", "name", "a", "name", "a", "note", "name"]);
}

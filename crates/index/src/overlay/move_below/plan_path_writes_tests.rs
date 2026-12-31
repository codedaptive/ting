// codechi:test zut
use super::path_writes::PathWrites;
use super::plan_path_writes::plan_path_writes;
use shared::{Language, Node, NodeKind};
use std::collections::BTreeSet;
use store::layer_file::{HeldPath, NodePair};

fn node(id: &str, file: &str, name: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: file.into(),
        language: Language::Rust,
        start_line: line,
        end_line: line,
        start_column: 0,
        end_column: 1,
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
        updated_at: 0,
    }
}

#[test]
fn writes_entering_paths_and_repairs_against_below_only_for_entering_and_staying() {
    for (name, entering, staying, expected) in [
        (
            "enter with one-line shift; stay with rename",
            BTreeSet::from(["new.rs".into()]),
            BTreeSet::from(["stay.rs".into()]),
            PathWrites {
                held: vec![HeldPath { path: "new.rs".into(), blob_id: Some("blob".into()) }],
                pairs: [
                    ("new.rs".into(), vec![
                        NodePair { layer_node_id: "added".into(), base_node_id: "second".into() },
                        NodePair { layer_node_id: "shifted".into(), base_node_id: "base".into() },
                    ]),
                    ("stay.rs".into(), vec![]),
                ].into(),
                unpaired_below: vec!["old".into()],
                ..PathWrites::default()
            },
        ),
        (
            "enter as tombstone",
            BTreeSet::from(["gone.rs".into()]),
            BTreeSet::new(),
            PathWrites {
                pairs: [("gone.rs".into(), vec![])].into(),
                tombstones: vec!["gone.rs".into()],
                unpaired_below: vec!["absent".into()],
                ..PathWrites::default()
            },
        ),
    ] {
        let actual = plan_path_writes(
            &entering,
            &staying,
            &|path| (path != "gone.rs").then(|| "blob".into()),
            &|path| match path {
                "new.rs" => vec![node("shifted", path, "run", 2), node("added", path, "go", 4)],
                "stay.rs" => vec![node("renamed", path, "start", 1)],
                _ => vec![],
            },
            &|path| match path {
                "new.rs" => vec![node("base", path, "run", 1), node("second", path, "go", 3)],
                "stay.rs" => vec![node("old", path, "run", 1)],
                _ => vec![node("absent", path, "run", 1)],
            },
        );
        assert_eq!(actual, expected, "{name}");
    }
}

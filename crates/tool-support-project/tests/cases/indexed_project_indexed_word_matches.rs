use search_api::NameRead;
use crate::test_project::{file_record, node, TestProject};
use shared_model::{Language, Node, NodeKind};
use store_location::database_path;
use store_handle::Store;

fn with_text(id: &str, name: &str, docstring: &str, kind: NodeKind) -> Node {
    Node {
        qualified_name: name.into(),
        name: name.into(),
        docstring: Some(docstring.into()),
        ..node(id, kind, "src/a.rs", Language::Rust)
    }
}

#[test]
fn absence_needs_a_sidecar_and_only_live_definitions_count() {
    let probe = vec!["parse".to_string(), "needle".into(), "onlyid".into()];
    for sidecar in [true, false] {
        let dir = TestProject::with_rows(
            "probe",
            &[with_text("onlyid", "parse_config", "needle", NodeKind::Function)],
            &[],
            &[file_record("src/a.rs", Language::Rust, 1)],
            sidecar,
        );
        let project = dir.open();
        let unseen = project.unseen_explore_names(&probe).unwrap();
        if sidecar {
            assert_eq!(unseen, ["onlyid"]);
        } else {
            assert!(unseen.is_empty());
        }
    }
}

#[test]
fn a_missing_live_row_cannot_prove_a_prefix_match() {
    let dir = TestProject::with_rows(
        "probe-deleted",
        &[with_text("f1", "parse_config", "", NodeKind::Function)],
        &[],
        &[file_record("src/a.rs", Language::Rust, 1)],
        true,
    );
    let writer = Store::open_writer(&database_path(dir.root())).unwrap();
    assert_eq!(writer.delete_file_rows("src/a.rs").unwrap(), 1);
    writer.close().unwrap();
    assert_eq!(dir.open().unseen_explore_names(&["parse".into()]).unwrap(), ["parse"]);
}

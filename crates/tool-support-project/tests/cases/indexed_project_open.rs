use graph::graph::reader::GraphReader;
use tool_protocol::ProjectHandle;
use shared::test_support::TempDir;
use shared::Language;
use store::location::database_path;

use crate::test_project::TestProject;
use tool_support_project::IndexedProject;

#[test]
fn opens_the_index_under_the_canonical_root_with_its_sidecar() {
    let project = TestProject::new("open", &[("src/a.rs", Language::Rust, 3)], true);
    let spelled = project.root().join("src").join("..");
    let opened = IndexedProject::open(&spelled).unwrap();
    assert_eq!(opened.root(), project.root());
    assert_eq!(opened.db_path(), database_path(project.root()));
    assert_eq!(opened.graph().node_count(), 3);
    assert!(opened.search().unwrap().is_some());
    assert!(opened.opened_stat().db_bytes > 0);
}

#[test]
fn no_index_is_the_database_open_failure_and_creates_nothing() {
    let dir = TempDir::new("open-none");
    let Err(err) = IndexedProject::open(&dir.path) else {
        panic!("opened a project with no index");
    };
    assert!(err.starts_with("Could not open the Ting database at "), "{err}");
    assert!(err.contains("no index at"), "{err}");
    assert!(!database_path(&dir.path).exists());
}

#[test]
fn indexed_units() {
    let project=TestProject::new("units",&[("p/x.py",Language::Python,1)],false);
    tool_protocol::contracts::indexed_project(&project.open(), "p/x.py");
}

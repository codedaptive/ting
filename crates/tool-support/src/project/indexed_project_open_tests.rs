// codechi:test rit
use ::shared::test_support::TempDir;
use ::shared::Language;
use ::store::location::database_path;
use ::graph::graph::reader::GraphReader;

use super::indexed_project::IndexedProject;
use super::test_project::TestProject;

#[test]
fn rit_open_loads_no_sidecar_until_the_first_search() {
    let project = TestProject::new("open", &[("src/a.rs", Language::Rust, 3)], true);
    let spelled = project.root().join("src").join("..");
    let opened = IndexedProject::open(&spelled).unwrap();
    assert_eq!(opened.root, project.root());
    assert_eq!(opened.db_path, database_path(project.root()));
    assert_eq!(opened.graph.node_count(), 3);
    assert!(opened.search.lock().unwrap().is_empty());
    assert!(opened.search().unwrap().is_some());
    assert_eq!(opened.search.lock().unwrap().len(), 1);
    assert!(opened.opened_stat.db_bytes > 0);
}

#[test]
fn rit_no_sidecar_opens_without_one() {
    let project = TestProject::new("open-no-sidecar", &[("a.rs", Language::Rust, 1)], false);
    let opened = project.open();
    assert!(opened.search.lock().unwrap().is_empty());
}

#[test]
fn rit_no_index_is_the_database_open_failure_and_creates_nothing() {
    let dir = TempDir::new("open-none");
    let Err(err) = IndexedProject::open(&dir.path) else {
        panic!("opened a project with no index");
    };
    assert!(
        err.starts_with("Could not open the Ting database at "),
        "{err}"
    );
    assert!(err.contains("no index at"), "{err}");
    assert!(!database_path(&dir.path).exists());
}

// codechi:test rit
use super::test_opener::{counting_opener, counting_status_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::Arc;

#[test]
fn closes_every_project_and_refuses_later_opens() {
    let tmp = TempDir::new("proj-close-all");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), None);
    drop(table.open(&tmp.path).unwrap());
    table.close_all();
    assert_eq!(counts.get(), (1, 1));
    assert!(table.roots().is_empty());
    assert!(table.open(&tmp.path).is_err());
}

#[test]
fn shutdown_drops_status_and_refuses_another_read() {
    let counts = Arc::new(Counts::default());
    let projects = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_status_opener(counting_status_opener(counts.clone()));
    let root = std::path::Path::new("/status");
    drop(projects.open_status_in(root, None, None).unwrap());
    assert_eq!(counts.get(), (1, 0));
    projects.close_all();
    assert_eq!(counts.get(), (1, 1));
    assert!(projects.open_status_in(root, None, None).is_err());
}

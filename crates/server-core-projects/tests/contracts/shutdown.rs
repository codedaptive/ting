use tool_protocol::Projects;
use super::opener::{counting_opener, Counts};
use ::shared::test_support::TempDir;
use server_core_projects::projects::OpenProjects;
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

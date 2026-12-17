use tool_protocol::Projects;
use super::opener::{counting_opener, Counts};
use ::shared::test_support::TempDir;
use server_core_projects::projects::OpenProjects;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn release_waits_for_a_call_still_using_the_project() {
    let tmp = TempDir::new("proj-release-busy");
    let counts = Arc::new(Counts::default());
    let table = Arc::new(OpenProjects::new(counting_opener(counts.clone()), None));
    let in_use = table.open(&tmp.path).unwrap();
    let releaser = {
        let (table, root) = (table.clone(), tmp.path.clone());
        std::thread::spawn(move || table.release(&root))
    };
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(counts.get(), (1, 0), "closed while a call held it");
    drop(in_use);
    assert!(releaser.join().unwrap());
    assert_eq!(counts.get(), (1, 1));
}

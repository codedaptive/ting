// codechi:test rit
use super::spawn_idle_closer;
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn closes_an_idle_project_in_the_background_and_ends_with_the_table() {
    let tmp = TempDir::new("proj-closer");
    let counts = Arc::new(Counts::default());
    let table = Arc::new(OpenProjects::new(
        counting_opener(counts.clone()),
        Some(Duration::from_millis(100)),
    ));
    let closer = spawn_idle_closer(table.clone());
    drop(table.open(&tmp.path).unwrap());
    let deadline = Instant::now() + Duration::from_secs(3);
    while counts.get().1 == 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(counts.get(), (1, 1));
    assert!(table.roots().is_empty());
    table.close_all();
    closer.join().unwrap();
}

// codechi:test zit

use std::sync::{mpsc, Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ::store::location::database_path;
use serde_json::json;

use crate::builder_service_support::in_process_with;
use crate::support::{temp_tree, write};

#[test]
fn zit_a_failed_open_is_never_queued_again_by_the_builder_on_its_own() {
    let tree = temp_tree("failed-open-retry");
    let folder = tree.root.join("plain");
    write(&folder, "file.rs", "pub fn fixture() {}\n");
    let db = database_path(&folder);
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    std::fs::write(&db, b"not a sqlite database").unwrap();
    let root = folder.to_str().unwrap();
    let start = format!(" job start open {root}");
    let (release, released) = mpsc::channel::<()>();
    let released = Mutex::new(released);
    let starts_seen = AtomicUsize::new(0);
    let (mut wire, jobs, serving) = in_process_with(&tree.root.join("state"), |options| {
        options.timing.poll = Duration::from_millis(20);
        options.timing.open_wait = Duration::ZERO;
        let forward = options.job_log.clone();
        options.job_log = Arc::new(move |line| {
            forward(line);
            if line.ends_with(&start) && starts_seen.fetch_add(1, Ordering::SeqCst) == 1 {
                let _ = released.lock().unwrap().recv();
            }
        });
    });
    let first = wire.request("ensure", json!({"projectPath": root}));
    assert_eq!(first["ok"], true, "rule 10: {first}");
    assert!(jobs.wait_for(|lines| lines.iter().any(|line|
        line.contains(&format!(" job end open {root} failed:")))), "rule 10: {:?}", jobs.all());
    std::thread::sleep(Duration::from_millis(200));
    let starts = || jobs.all().iter().filter(|line| line.ends_with(&format!(" job start open {root}"))).count();
    let before = starts();
    let retry = wire.request("ensure", json!({"projectPath": root}));
    let retried = jobs.wait_for(|lines| lines.iter().filter(|line|
        line.ends_with(&format!(" job start open {root}"))).count() >= 2);
    let answers: Vec<_> = (0..5).map(|_| wire.request("ensure", json!({"projectPath": root}))).collect();
    let count = starts();
    release.send(()).unwrap();
    assert_eq!(before, 1, "rule 10: builder retried without a caller: {:?}", jobs.all());
    assert_eq!(retry["ok"], true, "rule 10: {retry}");
    assert!(retried, "rule 10: caller did not queue a retry: {:?}", jobs.all());
    assert!(answers.iter().all(|answer| answer["ok"] == true), "rule 10: {answers:?}");
    assert_eq!(count, 2, "rule 10: repeated calls queued extra opens: {:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
}

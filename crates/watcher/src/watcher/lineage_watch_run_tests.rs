// codechi:test zut
use std::path::PathBuf;
use std::sync::mpsc;

use super::lineage_watch_run::lineage_watch_run;

#[test]
fn lineage_watch_run_notifies_for_errors_and_matching_events() {
    let target = PathBuf::from("/target");
    for (case, event, expected) in [
        ("error", Err(notify::Error::generic("watch failed")), 1),
        ("matching", Ok(notify::Event::new(notify::EventKind::Any).add_path(PathBuf::from("/target/HEAD"))), 1),
        ("unrelated", Ok(notify::Event::new(notify::EventKind::Any).add_path(PathBuf::from("/other/HEAD"))), 0),
    ] {
        let (sender, inbox) = mpsc::channel();
        sender.send(event).unwrap();
        drop(sender);
        let mut calls = 0;
        lineage_watch_run(inbox, vec![target.clone()], || calls += 1);
        assert_eq!(calls, expected, "{case}");
    }
}

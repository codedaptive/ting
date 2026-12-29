// codechi:test zut
use std::cell::RefCell;

use super::buffered_answer::buffered_answer;
use super::job_outcome::JobOutcome;
use super::pre_install_replay::PreInstallReplay;
use ::index::{new_index_result, SyncResult};
use ::watch_sync::WatchSyncError;

fn synced(modified: &[&str]) -> SyncResult {
    SyncResult {
        success: true,
        cancelled: false,
        files_checked: modified.len(),
        added: Vec::new(),
        modified: modified.iter().map(|path| path.to_string()).collect(),
        removed: Vec::new(),
        unchanged: 0,
        failed: Vec::new(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(0, 0.0),
        warnings: Vec::new(),
    }
}

#[test]
fn buffered_answer_is_the_outcome_of_the_job_that_replays_the_burst() {
    type Row = (&'static str, PreInstallReplay, Option<JobOutcome>, Option<&'static str>, Result<Vec<&'static str>, WatchSyncError>);
    let rows: [Row; 5] = [
        (
            "replayed: the driver clears the paths only on the replay job's own success",
            PreInstallReplay::Job("job-7".into()),
            Some(Ok(Some(synced(&["src/a.rs"])))),
            Some("job-7"),
            Ok(vec!["src/a.rs"]),
        ),
        (
            "the replay job failed: an error, so the paths stay pending and are retried",
            PreInstallReplay::Job("job-7".into()),
            Some(Err(WatchSyncError::Failed("store write".into()))),
            Some("job-7"),
            Err(WatchSyncError::Failed("store write".into())),
        ),
        (
            "a catch-up covers the burst: its success clears them",
            PreInstallReplay::Job("catch-up-3".into()),
            Some(Ok(None)),
            Some("catch-up-3"),
            Ok(vec![]),
        ),
        ("installed with nothing to replay: an empty sync", PreInstallReplay::Nothing, None, None, Ok(vec![])),
        (
            "the open stopped before install: an error, so the paths stay pending",
            PreInstallReplay::Lost("the open stopped".into()),
            None,
            None,
            Err(WatchSyncError::Failed("the open stopped".into())),
        ),
    ];
    for (name, replay, outcome, awaited, expected) in rows {
        let asked = RefCell::new(Vec::new());
        let mut outcome = outcome;
        let answer = buffered_answer(replay, |id| {
            asked.borrow_mut().push(id.to_string());
            outcome.take().expect("a job awaited only when one replays the burst")
        });
        assert_eq!(asked.into_inner(), awaited.map(String::from).into_iter().collect::<Vec<_>>(), "{name}");
        match (answer, expected) {
            (Ok(result), Ok(modified)) => {
                assert!(result.success, "{name}");
                assert_eq!(result.modified, modified.into_iter().map(String::from).collect::<Vec<_>>(), "{name}");
            }
            (Err(error), Err(want)) => assert_eq!(error, want, "{name}"),
            (answer, want) => panic!("{name}: {answer:?}, want {want:?}"),
        }
    }
}

// codechi:test rit
use super::catch_job_panic::catch_job_panic;
use super::job_outcome::JobOutcome;
use crate::JobKind;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

#[test]
fn catch_job_panic_passes_an_answer_through_and_turns_a_panic_into_a_failure() {
    let job = QueuedJob {
        id: "x".into(),
        kind: JobKind::ColdBuild,
        root: "/r".into(),
        folder: None,
        paths: vec![],
        also_roots: vec![],
        attempt: 0,
        not_before_ms: 0,
        size: crate::BuildSize::Large,
    };
    let rows: [(&str, Box<dyn FnOnce() -> JobOutcome>, JobOutcome); 3] = [
        ("an Ok answer", Box::new(|| Ok(None)), Ok(None)),
        (
            "an Err answer",
            Box::new(|| Err(WatchSyncError::Failed("no store".into()))),
            Err(WatchSyncError::Failed("no store".into())),
        ),
        (
            "a panic",
            Box::new(|| panic!("the store vanished")),
            Err(WatchSyncError::Failed("the cold-build job of /r panicked: the store vanished".into())),
        ),
    ];
    for (case, run, expected) in rows {
        assert_eq!(catch_job_panic(&job, run), expected, "{case}");
    }
}

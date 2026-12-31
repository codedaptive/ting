use super::{head_sync_wait, wait_for_head};
use crate::builder::{synced, ProjectBuilder, ProjectEnsureOutcome};
use ::builder::{FreshnessCheck, SyncAnswer};
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Case {
    Absent,
    Current,
    CheckFailed,
    CheckBlocked,
    NotHeld,
    Synced,
    SyncBlocked,
    SyncFailed,
    SyncUnfinished,
    SyncCancelled,
}

struct HeadBuilder {
    case: Case,
    calls: mpsc::Sender<String>,
    release: Mutex<mpsc::Receiver<()>>,
}

impl ProjectBuilder for HeadBuilder {
    fn check_freshness_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Option<Result<FreshnessCheck, WatchSyncError>> {
        self.calls.send(format!("check {} {}", root.display(), folder.unwrap_or_default())).unwrap();
        match self.case {
            Case::Absent => None,
            Case::Current => Some(Ok(FreshnessCheck::Current)),
            Case::CheckFailed => Some(Err(WatchSyncError::Failed("check failed".into()))),
            Case::NotHeld => Some(Err(WatchSyncError::NotHeld("not held".into()))),
            Case::CheckBlocked => {
                let _ = self.release.lock().unwrap().recv();
                Some(Ok(FreshnessCheck::Current))
            }
            _ => Some(Ok(FreshnessCheck::SyncQueued)),
        }
    }

    fn sync_in(&self, root: &Path, folder: Option<&str>) -> Option<Result<SyncAnswer, WatchSyncError>> {
        self.calls.send(format!("sync {} {}", root.display(), folder.unwrap_or_default())).unwrap();
        if self.case == Case::SyncBlocked {
            let _ = self.release.lock().unwrap().recv();
        }
        if self.case == Case::SyncFailed {
            return Some(Err(WatchSyncError::Failed("sync failed".into())));
        }
        let mut answer = synced(&[], &[], &[]);
        answer.success = self.case != Case::SyncUnfinished;
        answer.cancelled = self.case == Case::SyncCancelled;
        Some(Ok(answer))
    }

    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        panic!("unexpected ensure")
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn zut_head_sync_wait_syncs_only_a_queued_root_in_its_folder() {
    let checked = &["check /repo .custom"][..];
    let queued = &["check /repo .custom", "sync /repo .custom"][..];
    let unanswered = Some("the index may be behind HEAD: the check of HEAD did not answer within the call's time bound");
    let pending = Some("the index is behind HEAD: a sync to HEAD is in progress and did not finish within the call's time bound");
    let failed = Some("the index is behind HEAD: its sync to HEAD failed");
    #[derive(Debug, Clone, Copy)]
    enum Evidence {
        Recorded,
        None,
        Blocked,
    }
    for (case, evidence, expected, calls, reads) in [
        (Case::Absent, Evidence::Recorded, None, checked, Some(0)),
        (Case::Current, Evidence::Recorded, None, checked, Some(0)),
        (Case::CheckFailed, Evidence::Recorded, unanswered, checked, Some(1)),
        (Case::CheckFailed, Evidence::None, None, checked, Some(1)),
        (Case::CheckBlocked, Evidence::Recorded, unanswered, checked, Some(0)),
        (Case::CheckBlocked, Evidence::None, unanswered, checked, Some(0)),
        (Case::NotHeld, Evidence::Recorded, unanswered, checked, Some(1)),
        (Case::NotHeld, Evidence::None, None, checked, Some(1)),
        (Case::NotHeld, Evidence::Blocked, unanswered, checked, None),
        (Case::Synced, Evidence::Recorded, None, queued, Some(0)),
        (Case::SyncBlocked, Evidence::Recorded, pending, queued, Some(0)),
        (Case::SyncFailed, Evidence::Recorded, failed, queued, Some(0)),
        (Case::SyncUnfinished, Evidence::Recorded, failed, queued, Some(0)),
        (Case::SyncCancelled, Evidence::Recorded, failed, queued, Some(0)),
    ] {
        let (release_read, blocked_read) = mpsc::channel::<()>();
        let read_count = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&read_count);
        let revision_recorded = Box::new(move || {
            count.fetch_add(1, Ordering::Relaxed);
            match evidence {
                Evidence::Recorded => true,
                Evidence::None => false,
                Evidence::Blocked => blocked_read.recv().is_ok(),
            }
        });
        let (release, blocked) = mpsc::channel();
        let (record, recorded) = mpsc::channel();
        let builder: Arc<dyn ProjectBuilder> = Arc::new(HeadBuilder {
            case,
            calls: record,
            release: Mutex::new(blocked),
        });
        let root = Path::new("/repo");
        let folder = Some(".custom");
        let id = serde_json::json!(7);
        let detail = match (case, evidence) {
            (Case::CheckBlocked, _) => {
                head_sync_wait(&builder, revision_recorded, root, folder, Duration::ZERO, &id)
            }
            (Case::SyncBlocked, _) | (Case::NotHeld, Evidence::Blocked) => {
                let (send, check) = mpsc::channel();
                send.send(builder.check_freshness_in(root, folder)).unwrap();
                let bound = if case == Case::SyncBlocked { Duration::ZERO } else { Duration::from_millis(50) };
                let (detail, waited) =
                    wait_for_head(&builder, revision_recorded, root, folder, check, Instant::now(), bound);
                assert_eq!(waited.is_some(), case == Case::SyncBlocked, "{case:?}");
                detail
            }
            _ => head_sync_wait(&builder, revision_recorded, root, folder, Duration::from_secs(30), &id),
        };
        assert_eq!(detail, expected, "{case:?} {evidence:?}");
        if let Some(reads) = reads {
            assert_eq!(read_count.load(Ordering::Relaxed), reads, "{case:?} {evidence:?}");
        }
        drop(release_read);
        drop(release);
        drop(builder);
        assert_eq!(recorded.into_iter().collect::<Vec<_>>(), calls, "{case:?} {evidence:?}");
    }
}

#[test]
fn zut_head_sync_wait_records_queued_syncs_and_unanswered_checks_only() {
    let root = Path::new("/repo");
    let bound = Duration::from_secs(30);
    for (case, limit, expected_detail, expected_wait) in [
        (Case::Absent, bound, false, false),
        (Case::Current, bound, false, false),
        (Case::CheckFailed, bound, false, false),
        (Case::CheckBlocked, Duration::ZERO, true, true),
        (Case::CheckBlocked, bound, false, true),
        (Case::Synced, bound, false, true),
        (Case::SyncFailed, bound, true, true),
    ] {
        let (calls, _recorded) = mpsc::channel();
        let builder: Arc<dyn ProjectBuilder> = Arc::new(HeadBuilder {
            case,
            calls,
            release: Mutex::new(mpsc::channel().1),
        });
        let (send, check) = mpsc::channel();
        match case {
            Case::CheckBlocked if limit.is_zero() => {}
            Case::CheckBlocked => drop(send),
            _ => send.send(builder.check_freshness_in(root, None)).unwrap(),
        }
        let (detail, waited) =
            wait_for_head(&builder, Box::new(|| false), root, None, check, Instant::now(), limit);
        assert_eq!(detail.is_some(), expected_detail, "{case:?} {limit:?}");
        assert_eq!(waited.is_some(), expected_wait, "{case:?} {limit:?}");
    }
}

use super::{head_sync_wait, wait_for_head};
use crate::builder::{synced, ProjectBuilder, ProjectEnsureOutcome};
use ::builder::{FreshnessCheck, SyncAnswer};
use ::watch_sync::WatchSyncError;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Case {
    Absent,
    Current,
    CheckFailed,
    CheckBlocked,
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
    for (case, expected, calls) in [
        (Case::Absent, None, checked),
        (Case::Current, None, checked),
        (Case::CheckFailed, unanswered, checked),
        (Case::CheckBlocked, unanswered, checked),
        (Case::Synced, None, queued),
        (Case::SyncBlocked, pending, queued),
        (Case::SyncFailed, failed, queued),
        (Case::SyncUnfinished, failed, queued),
        (Case::SyncCancelled, failed, queued),
    ] {
        let (release, blocked) = mpsc::channel();
        let (record, recorded) = mpsc::channel();
        let builder: Arc<dyn ProjectBuilder> = Arc::new(HeadBuilder {
            case,
            calls: record,
            release: Mutex::new(blocked),
        });
        let root = Path::new("/repo");
        let folder = Some(".custom");
        let detail = match case {
            Case::CheckBlocked => head_sync_wait(&builder, root, folder, Duration::ZERO),
            Case::SyncBlocked => {
                let (send, check) = mpsc::channel();
                send.send(builder.check_freshness_in(root, folder)).unwrap();
                wait_for_head(&builder, root, folder, check, Instant::now() + Duration::ZERO)
            }
            _ => head_sync_wait(&builder, root, folder, Duration::from_secs(30)),
        };
        assert_eq!(detail, expected, "{case:?}");
        drop(release);
        drop(builder);
        assert_eq!(recorded.into_iter().collect::<Vec<_>>(), calls, "{case:?}");
    }
}

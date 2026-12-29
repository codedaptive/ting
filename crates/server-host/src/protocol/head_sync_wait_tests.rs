use super::{head_sync_wait, wait_for_head};
use crate::builder::{synced, ProjectBuilder, ProjectEnsureOutcome};
use ::builder::{FreshnessCheck, SyncAnswer};
use ::repo_state::{fake_vcs::FakeVcs, Revision, VcsError};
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
    let tracked = Some("abc");
    for (case, revision, expected, calls) in [
        (Case::Absent, tracked, None, checked),
        (Case::Current, tracked, None, checked),
        (Case::CheckFailed, tracked, unanswered, checked),
        (Case::CheckFailed, None, None, checked),
        (Case::CheckBlocked, tracked, unanswered, checked),
        (Case::CheckBlocked, None, None, checked),
        (Case::NotHeld, tracked, unanswered, checked),
        (Case::NotHeld, None, None, checked),
        (Case::NotHeld, Some(""), None, checked),
        (Case::Synced, tracked, None, queued),
        (Case::SyncBlocked, tracked, pending, queued),
        (Case::SyncFailed, tracked, failed, queued),
        (Case::SyncUnfinished, tracked, failed, queued),
        (Case::SyncCancelled, tracked, failed, queued),
    ] {
        let vcs = FakeVcs {
            revision: Box::new(move |_| revision.map(|text| Revision(text.into())).ok_or(VcsError::NotAWorkingCopy)),
            ..FakeVcs::default()
        };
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
            Case::CheckBlocked => head_sync_wait(&builder, &vcs, root, folder, Duration::ZERO),
            Case::SyncBlocked => {
                let (send, check) = mpsc::channel();
                send.send(builder.check_freshness_in(root, folder)).unwrap();
                wait_for_head(&builder, &vcs, root, folder, check, Instant::now() + Duration::ZERO)
            }
            _ => head_sync_wait(&builder, &vcs, root, folder, Duration::from_secs(30)),
        };
        assert_eq!(detail, expected, "{case:?} {revision:?}");
        drop(release);
        drop(builder);
        assert_eq!(recorded.into_iter().collect::<Vec<_>>(), calls, "{case:?} {revision:?}");
        match case {
            Case::CheckFailed | Case::CheckBlocked | Case::NotHeld => {
                assert_eq!(vcs.calls.into_inner(), [("revision", root.to_owned())], "{case:?} {revision:?}");
            }
            _ => assert!(vcs.calls.borrow().is_empty(), "{case:?} {revision:?}"),
        }
    }
}

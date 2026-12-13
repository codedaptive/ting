use super::sync::synced;
use ::server_core_fresh::protocol::{FreshSync, FreshSyncError, FreshSyncRace};
use ::watch_sync::WatchSyncError;
use builder::SyncAnswer;
use server_host_builder::builder::{BuilderFreshSync, ProjectBuilder, ProjectEnsureOutcome};
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

struct BlockingBuilder(Mutex<mpsc::Receiver<()>>);

impl ProjectBuilder for BlockingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, _: &Path) -> Option<Result<Option<SyncAnswer>, WatchSyncError>> {
        let _ = self.0.lock().unwrap().recv();
        Some(Ok(Some(synced(0))))
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

struct PanickingBuilder;

impl ProjectBuilder for PanickingBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome {
        ProjectEnsureOutcome::default()
    }

    fn sync(&self, _: &Path) -> Option<Result<Option<SyncAnswer>, WatchSyncError>> {
        panic!("builder panic");
    }

    fn release(&self, _: &Path) {}
    fn stop(&self) {}
}

#[test]
fn sync_within_reports_timeout_when_builder_does_not_answer() {
    let (sender, receiver) = mpsc::channel();
    let handle = BuilderFreshSync::new(Arc::new(BlockingBuilder(Mutex::new(receiver))));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_millis(20)),
        Err(FreshSyncError::Failed("the index builder did not answer within 20 ms".into()))
    );
    drop(sender);
}

#[test]
fn sync_racing_maps_builder_panic_to_failed() {
    let FreshSyncRace::Done(got) = BuilderFreshSync::new(Arc::new(PanickingBuilder))
        .sync_racing(Path::new("/fresh/root"), Duration::from_secs(30))
    else {
        panic!("a sync thread that ends without an answer is done");
    };
    assert_eq!(got, Err(FreshSyncError::Failed("sync failed".into())));
}

#[test]
fn sync_racing_hands_back_the_still_running_sync() {
    let (release, blocked) = mpsc::channel();
    let handle = BuilderFreshSync::new(Arc::new(BlockingBuilder(Mutex::new(blocked))));

    let FreshSyncRace::StillRunning(settled) =
        handle.sync_racing(Path::new("/fresh/root"), Duration::from_millis(20))
    else {
        panic!("the builder has not answered by the bound");
    };
    release.send(()).unwrap();
    assert_eq!(settled.recv(), Ok(Ok(2)));
}

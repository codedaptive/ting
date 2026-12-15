use server_builder_fake::RecordingBuilder;
use super::sync::synced;
use tool_protocol::{FreshSync, FreshSyncError, FreshSyncRace};
use server_host_session::builder::BuilderFreshSync;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

fn blocking(rx: mpsc::Receiver<()>) -> Arc<RecordingBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>> {
    let mut fake = RecordingBuilder::default();
    let rx = Mutex::new(rx);
    fake.before_sync = Some(Box::new(move || { let _ = rx.lock().unwrap().recv(); }));
    fake.answer = Some(Ok(Some(synced(0))));
    Arc::new(fake)
}

#[test]
fn sync_within_reports_timeout_when_builder_does_not_answer() {
    let (sender, receiver) = mpsc::channel();
    let handle = BuilderFreshSync::new(blocking(receiver));

    assert_eq!(
        handle.sync_within(Path::new("/fresh/root"), Duration::from_millis(20)),
        Err(FreshSyncError::Failed("the index builder did not answer within 20 ms".into()))
    );
    drop(sender);
}

#[test]
fn sync_racing_maps_builder_panic_to_failed() {
    let mut fake = RecordingBuilder::default();
    fake.before_sync = Some(Box::new(|| panic!("builder panic")));
    let FreshSyncRace::Done(got) = BuilderFreshSync::new(Arc::new(fake))
        .sync_racing(Path::new("/fresh/root"), Duration::from_secs(30))
    else {
        panic!("a sync thread that ends without an answer is done");
    };
    assert_eq!(got, Err(FreshSyncError::Failed("sync failed".into())));
}

#[test]
fn sync_racing_hands_back_the_still_running_sync() {
    let (release, blocked) = mpsc::channel();
    let handle = BuilderFreshSync::new(blocking(blocked));

    let settled = tool_protocol::contracts::fresh_sync::pending(
        &handle, Path::new("/fresh/root"), Duration::from_millis(20),
    );
    release.send(()).unwrap();
    assert_eq!(settled.recv(), Ok(Ok(2)));
}

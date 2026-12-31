// codechi:test zit
use std::path::Path;

use super::builder_test_support::{default_key, idle_shared};
use super::release_end::ReleaseEnd;
use super::removal_refusal::removal_refusal;
use ::watch_sync::WatchSyncError;

#[test]
fn zit_a_stop_during_the_release_refuses_with_the_uninit_stopping_line() {
    let (shared, _) = idle_shared("removal-refusal-stopping");
    let key = default_key("/r");
    shared.lock().store_users.insert(key.clone(), vec!["a status read"]);
    let rows = [
        (
            ReleaseEnd::Stopping,
            WatchSyncError::Failed("the index builder is stopping, nothing was removed, run uninit again".into()),
        ),
        (
            ReleaseEnd::CloseFailed("disk I/O error".into()),
            WatchSyncError::Failed("could not close the index of /r: disk I/O error; uninit removed nothing".into()),
        ),
    ];
    for (end, expected) in rows {
        assert_eq!(removal_refusal(&shared, Path::new("/r"), &key, end), Some(expected));
    }
}

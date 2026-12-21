// codechi:test zit
use super::builder_test_support::idle_shared;
use super::sync_place_of::sync_place_of;
use super::QueuePlace;
use crate::JobKind;

#[test]
fn sync_place_of_matches_the_canonical_root_and_folder() {
    let (shared, _recorded) = idle_shared("sync-place-key");
    let root = shared.options.state_dir.canonicalize().unwrap();
    let alias = root.join("..").join(root.file_name().unwrap());
    shared.lock().queue.enqueue(JobKind::Sync, root.to_str().unwrap(), None, &[]).unwrap();
    shared.lock().queue.lease_next().unwrap();
    for (folder, expected) in [(None, Some(QueuePlace::Running)), (Some("alt"), None)] {
        assert_eq!(sync_place_of(&shared, alias.to_str().unwrap(), folder), expected, "{folder:?}");
    }
}

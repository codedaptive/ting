// codechi:test zit

use ::index::{index_repo, sync_paths, NoSearchSink};
use ::repo_state::{count_pending_changes_report, ChangesSinceIndexOptions, GitVcs, PendingChangeCounts, PendingChangeReport};
use ::store::{LayeredStore, Store};
use ::watcher::ChangeSet;

use crate::support::{git, options, write, Fixture};

#[test]
fn sparse_overlay_excludes_left_out_files_from_pending_counts() {
    let vcs = GitVcs::default();
    let f = Fixture::new("sparse-pending-overlay", &vcs);
    git(&f.folder, &["sparse-checkout", "set", "inside"]);
    write(&f.folder, "inside/a.rs", "pub fn synced_overlay() {}\n");
    drop(f.catch_up(&vcs));
    let reader = LayeredStore::open_reader(
        &f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap()),
    )
    .unwrap()
    .into_store();
    let scan = ChangesSinceIndexOptions::default().scan;
    assert_eq!(
        count_pending_changes_report(&f.folder, &reader, &scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 0, removed: 0 }, sparse_unread: false }
    );
    write(&f.folder, "outside/local.rs", "pub fn local() {}\n");
    assert_eq!(
        count_pending_changes_report(&f.folder, &reader, &scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 0, removed: 0 }, sparse_unread: false }
    );
    write(&f.folder, "inside/a.rs", "pub fn unsynced_overlay_change() {}\n");
    assert_eq!(
        count_pending_changes_report(&f.folder, &reader, &scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 1, removed: 0 }, sparse_unread: false }
    );
}

#[test]
fn sparse_plain_index_excludes_left_out_files_from_pending_counts() {
    let vcs = GitVcs::default();
    let f = Fixture::new("sparse-pending-plain", &vcs);
    let store = Store::open_writer(&f.tree.root.join("plain.db")).unwrap();
    let result = index_repo(&f.folder, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    git(&f.folder, &["sparse-checkout", "set", "inside"]);
    write(&f.folder, "inside/a.rs", "pub fn synced_plain() {}\n");
    let changes = ChangeSet { changed: vec!["inside/a.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&f.folder, &store, &changes, &options(&vcs), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let reader = Store::open_reader(store.path()).unwrap();
    let scan = ChangesSinceIndexOptions::default().scan;
    assert_eq!(
        count_pending_changes_report(&f.folder, &reader, &scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 0, removed: 0 }, sparse_unread: false }
    );
    write(&f.folder, "inside/a.rs", "pub fn unsynced_plain_change() {}\n");
    assert_eq!(
        count_pending_changes_report(&f.folder, &reader, &scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 1, removed: 0 }, sparse_unread: false }
    );
}

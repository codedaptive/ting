// codechi:test zit

use std::fs;

use ::index::{index_repo, sync_paths, NoSearchSink};
use ::repo_state::{count_changes_since_index, ChangesSinceIndexOptions, GitVcs, PendingChangeCounts};
use ::store::{LayeredStore, Store};
use ::watcher::ChangeSet;

use crate::support::{git, options, write, Fixture};

fn check_rows(f: &Fixture, reader: &Store, sibling_name: &str) {
    let scan = ChangesSinceIndexOptions::default().scan;
    let zero = PendingChangeCounts { added: 0, modified: 0, removed: 0 };
    let rows = [
        ("untracked_outside_cone", zero),
        ("untracked_new_top_folder", zero),
        ("sibling_worktree_edit", zero),
        ("held_added", PendingChangeCounts { added: 1, modified: 0, removed: 0 }),
        ("tracked_left_out_written", zero),
    ];
    let sibling = f.tree.root.join(sibling_name);
    let mut results = Vec::new();
    let mut mismatches = 0;
    for (name, expected) in rows {
        assert_eq!(count_changes_since_index(&f.folder, reader, &scan).unwrap(), zero, "settled before {name}");
        match name {
            "untracked_outside_cone" => write(&f.folder, "outside/new.rs", "pub fn n() {}\n"),
            "untracked_new_top_folder" => write(&f.folder, "runs/new.rs", "pub fn n() {}\n"),
            "sibling_worktree_edit" => {
                git(&f.folder, &["worktree", "add", "-q", sibling.to_str().unwrap()]);
                write(&sibling, "inside/a.rs", "pub fn sibling_edit() {}\n");
                write(&sibling, "inside/new.rs", "pub fn n() {}\n");
            }
            "held_added" => write(&f.folder, "inside/new.rs", "pub fn n() {}\n"),
            "tracked_left_out_written" => write(&f.folder, "outside/b.rs", "pub fn changed_outside() {}\n"),
            _ => unreachable!(),
        }
        let actual = count_changes_since_index(&f.folder, reader, &scan).unwrap();
        if actual != expected {
            mismatches += 1;
        }
        results.push(format!("{name}: expected {expected:?}, actual {actual:?}"));
        match name {
            "untracked_outside_cone" => fs::remove_file(f.folder.join("outside/new.rs")).unwrap(),
            "untracked_new_top_folder" => fs::remove_file(f.folder.join("runs/new.rs")).unwrap(),
            "sibling_worktree_edit" => {
                git(&f.folder, &["worktree", "remove", "--force", sibling.to_str().unwrap()]);
            }
            "held_added" => fs::remove_file(f.folder.join("inside/new.rs")).unwrap(),
            "tracked_left_out_written" => {
                fs::remove_file(f.folder.join("outside/b.rs")).unwrap();
                git(&f.folder, &["sparse-checkout", "reapply"]);
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(mismatches, 0, "\n{}", results.join("\n"));
}

#[test]
fn sparse_overlay_counts_only_held_paths() {
    let vcs = GitVcs::default();
    let f = Fixture::new("sparse-own-paths-overlay", &vcs);
    git(&f.folder, &["sparse-checkout", "set", "inside"]);
    write(&f.folder, "inside/a.rs", "pub fn synced_overlay() {}\n");
    drop(f.catch_up(&vcs));
    let reader = LayeredStore::open_reader(
        &f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap()),
    )
    .unwrap()
    .into_store();
    check_rows(&f, &reader, "sib-overlay");
}

#[test]
fn sparse_plain_index_counts_only_held_paths() {
    let vcs = GitVcs::default();
    let f = Fixture::new("sparse-own-paths-plain", &vcs);
    let store = Store::open_writer(&f.tree.root.join("plain.db")).unwrap();
    let result = index_repo(&f.folder, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    git(&f.folder, &["sparse-checkout", "set", "inside"]);
    write(&f.folder, "inside/a.rs", "pub fn synced_plain() {}\n");
    let changes = ChangeSet { changed: vec!["inside/a.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&f.folder, &store, &changes, &options(&vcs), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let reader = Store::open_reader(store.path()).unwrap();
    check_rows(&f, &reader, "sib-plain");
}

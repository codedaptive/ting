// codechi:test zit
//! The watcher crate's validation tests: a live `FileWatcher` on the OS's real file events, run in release by
//! `GROUP=validation` only. Debounces are short (100 to 300 ms); positive waits are on the change set
//! itself under the file-event hang guard, not a delivery bound. The "nothing yet" windows stay a few debounces.
//! Which of `added` and `changed` a new file lands in is only a hint on macOS (see `ChangeSet`), so the tests check
//! `read_again`, including every burst path in its first change set. The file tests write under `src/`, a folder
//! that exists before the watch starts, so a write there names its path and asks for no tree refresh. They check
//! the first change set that names any path, whatever its `full_rescan` flag: exactly the test's paths or, when the
//! OS dropped the test's event and probe files were written (`first_named_with_probes`), only the test's paths and
//! probes. A watcher that answers only with nameless rescans, or names the wrong paths, fails them. When no change
//! set comes for `SILENCE_WAIT`, each file test and both folder tests apply their own step again
//! (`next_reapplying`): the same writes, a fresh folder for the new-folder test, a fresh pre-made folder removed for
//! the removed-folder test, or for a delete the file written and removed again, so a named set still names only the
//! test's own paths.

mod support;

use std::cell::Cell;
use std::fs;
use std::time::Duration;

use crate::support::{assert_named, first_named_with_probes, next_reapplying, temp_tree, watch, write};

const QUICK: Duration = Duration::from_millis(100);
const A_BODY: &str = "fn a() {}";

#[test]
fn a_created_file_arrives_to_be_read() {
    let tree = temp_tree("live-create");
    fs::create_dir_all(tree.root.join("src")).unwrap();
    let (_watcher, sets) = watch(&tree.root, QUICK);
    let step = || write(&tree.root, "src/a.rs", A_BODY);
    step();
    let (set, probes) = first_named_with_probes(&sets, &tree.root, step);
    assert_named(&set, &probes, &["src/a.rs"], &[]);
}

#[test]
fn a_modified_file_arrives_to_be_read_again() {
    let tree = temp_tree("live-modify");
    write(&tree.root, "src/a.rs", A_BODY);
    let (_watcher, sets) = watch(&tree.root, QUICK);
    let step = || write(&tree.root, "src/a.rs", "fn a() { 1 }");
    step();
    let (set, probes) = first_named_with_probes(&sets, &tree.root, step);
    // macOS can report a write to an existing file as a create; either way it is read again, never removed.
    assert_named(&set, &probes, &["src/a.rs"], &[]);
}

#[test]
fn a_deleted_file_arrives_as_removed() {
    let tree = temp_tree("live-delete");
    write(&tree.root, "src/a.rs", A_BODY);
    let (_watcher, sets) = watch(&tree.root, QUICK);
    let path = tree.root.join("src/a.rs");
    fs::remove_file(&path).unwrap();
    // Written and removed again, the file is absent when the watcher flushes, so it lands in `removed`.
    let step = || {
        if !path.exists() {
            write(&tree.root, "src/a.rs", A_BODY);
            fs::remove_file(&path).unwrap();
        }
    };
    let (set, probes) = first_named_with_probes(&sets, &tree.root, step);
    assert_named(&set, &probes, &[], &["src/a.rs"]);
}

#[test]
fn a_burst_is_coalesced_into_one_change_set() {
    let tree = temp_tree("live-burst");
    fs::create_dir_all(tree.root.join("src")).unwrap();
    let (_watcher, sets) = watch(&tree.root, Duration::from_millis(300));
    let names = ["src/m0.rs", "src/m1.rs", "src/m2.rs", "src/m3.rs", "src/m4.rs", "src/m5.rs"];
    let step = || {
        for name in names {
            write(&tree.root, name, "fn m() {}");
        }
    };
    step();
    let (set, probes) = first_named_with_probes(&sets, &tree.root, step);
    // Every file of the burst in the first named change set.
    assert_named(&set, &probes, &names, &[]);
}

#[test]
fn ignored_paths_produce_nothing() {
    let tree = temp_tree("live-ignored");
    write(&tree.root, ".gitignore", "gen/\n");
    fs::create_dir_all(tree.root.join("node_modules/pkg")).unwrap();
    fs::create_dir_all(tree.root.join("gen")).unwrap();
    fs::create_dir_all(tree.root.join(".codegraph")).unwrap();
    fs::create_dir_all(tree.root.join("src")).unwrap();
    let (_watcher, sets) = watch(&tree.root, QUICK);
    let step = || {
        write(&tree.root, "node_modules/pkg/index.js", "x");
        write(&tree.root, "gen/out.rs", "x");
        write(&tree.root, ".codegraph/tessera.db", "x");
        write(&tree.root, "notes.txt", "x");
        write(&tree.root, "src/s.rs", "fn s() {}");
    };
    step();
    let (set, probes) = first_named_with_probes(&sets, &tree.root, step);
    // Only the source file in scope: notes.txt, node_modules, gen and .codegraph are never named.
    assert_named(&set, &probes, &["src/s.rs"], &[]);
}

#[test]
fn a_git_operation_holds_the_change_set_until_it_ends() {
    let tree = temp_tree("live-git-quiet");
    fs::create_dir_all(tree.root.join(".git")).unwrap();
    fs::create_dir_all(tree.root.join("src")).unwrap();
    write(&tree.root, ".git/index.lock", "");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    let step = || write(&tree.root, "src/a.rs", A_BODY);
    step();
    assert!(sets.recv_timeout(Duration::from_millis(500)).is_err(), "nothing while git holds its lock");
    fs::remove_file(tree.root.join(".git/index.lock")).unwrap();
    let (set, probes) = first_named_with_probes(&sets, &tree.root, step);
    assert_named(&set, &probes, &["src/a.rs"], &[]);
}

#[test]
fn a_new_folder_asks_for_a_full_rescan() {
    let tree = temp_tree("live-new-folder");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    // A fresh folder each time: once a folder exists, a write inside it is only a file event and asks for no rescan.
    let folder = Cell::new(0);
    let step = || {
        write(&tree.root, &format!("pkg{}/lib.rs", folder.get()), "fn l() {}");
        folder.set(folder.get() + 1);
    };
    step();
    let set = next_reapplying(&sets, &mut 0, step);
    assert!(set.full_rescan, "files written before the folder's watch exist only to a rescan: {set:?}");
}

#[test]
fn a_removed_folder_asks_for_a_full_rescan() {
    let tree = temp_tree("live-removed-folder");
    for n in 0..4 {
        write(&tree.root, &format!("pkg{n}/lib.rs"), "fn l() {}");
    }
    let (_watcher, sets) = watch(&tree.root, QUICK);
    // A removed folder cannot be removed again: four folders cover the first removal and MAX_PROBES re-applies.
    let folder = Cell::new(0);
    let step = || {
        fs::remove_dir_all(tree.root.join(format!("pkg{}", folder.get()))).unwrap();
        folder.set(folder.get() + 1);
    };
    step();
    let mut reapplied = 0;
    let mut set = next_reapplying(&sets, &mut reapplied, &step);
    while !set.full_rescan {
        set = next_reapplying(&sets, &mut reapplied, &step);
    }
    assert!(set.full_rescan);
}

#[test]
fn a_stopped_watcher_emits_nothing_more() {
    let tree = temp_tree("live-stop");
    let (mut watcher, sets) = watch(&tree.root, QUICK);
    watcher.stop();
    write(&tree.root, "a.rs", "fn a() {}");
    assert!(sets.recv_timeout(Duration::from_millis(300)).is_err());
    assert!(!watcher.is_active());
}

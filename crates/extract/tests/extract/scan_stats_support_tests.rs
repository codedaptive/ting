// codechi:test rit
//! Lifecycle of the scan fixtures from `tree`, `git_tree` and `plain_tree`: canonical, unique roots are removed on drop
//! and on unwind, overlapping git fixtures stay usable, git reads an empty global config, and no process-named config
//! file outlives the fixtures. The exact path git reads through its global config is not asserted.

use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::process::Command;

use ::source_files::ScanConfig;

use crate::scan_stats_support::{git_init, git_tree, plain_tree, scan, sorted, tree, write_files};

/// The config file named for this process: it must not exist once the fixtures have dropped.
fn gitconfig_file() -> PathBuf {
    std::env::temp_dir().join(format!("tessera-scan-stats-gitconfig-{}", std::process::id()))
}

#[test]
fn a_root_is_a_canonical_empty_folder() {
    let t = tree("canonical");
    assert_eq!(fs::canonicalize(&t.root).unwrap(), t.root);
    assert!(fs::read_dir(&t.root).unwrap().next().is_none());
}

#[test]
fn two_fixtures_with_the_same_name_never_share_a_root() {
    let a = tree("same-name");
    let b = tree("same-name");
    write_files(&a.root, &[("only-in-a.ts", "export {};")]);
    assert_ne!(a.root, b.root);
    assert!(!b.root.join("only-in-a.ts").exists());
}

#[test]
fn dropping_a_fixture_removes_its_root_with_nested_contents() {
    let t = tree("nested");
    write_files(&t.root, &[("deep/er/file.ts", "export {};"), ("repo/app.ts", "export {};")]);
    git_init(&t.root.join("repo"), true);
    let root = t.root.clone();
    drop(t);
    assert!(!root.exists(), "{} survived its drop", root.display());
}

#[test]
fn a_panic_while_holding_a_fixture_removes_its_root() {
    let mut held = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let t = tree("unwind");
        write_files(&t.root, &[("nested/file.ts", "export {};")]);
        held = Some(t.root.clone());
        panic!("the test body fails while holding its fixture");
    }));
    assert!(outcome.is_err());
    let root = held.expect("the body took its fixture before it panicked");
    assert!(!root.exists(), "{} survived the unwind", root.display());
}

#[test]
fn a_peer_unwinding_leaves_the_surviving_git_fixture_and_its_scan_intact() {
    let survivor = git_tree("survivor", &[("app.ts", "export const app = 1;")], true);
    let mut peer_root = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let peer = git_tree("peer", &[("peer.ts", "export {};")], true);
        peer_root = Some(peer.root.clone());
        panic!("the peer fails while holding its fixture");
    }));
    assert!(outcome.is_err());
    let peer_root = peer_root.expect("the peer took its fixture before it panicked");
    assert!(!peer_root.exists(), "{} survived the peer's unwind", peer_root.display());
    assert_eq!(sorted(&scan(&survivor.root, &ScanConfig::default()).files), ["app.ts"]);
}

#[test]
fn dropping_one_of_two_overlapping_git_fixtures_keeps_the_other_usable() {
    let first = git_tree("overlap-first", &[("first.ts", "export {};")], true);
    let second = git_tree("overlap-second", &[("second.ts", "export {};")], true);
    let first_root = first.root.clone();
    drop(first);
    assert!(!first_root.exists(), "{} survived its drop", first_root.display());
    assert_eq!(sorted(&scan(&second.root, &ScanConfig::default()).files), ["second.ts"]);
}

#[test]
fn git_reads_no_global_config_through_a_fixture() {
    let t = tree("global-config");
    let out = Command::new("git")
        .args(["config", "--global", "--list"])
        .current_dir(&t.root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.is_empty(), "{}", String::from_utf8_lossy(&out.stdout));
}

#[test]
fn no_process_named_git_config_file_outlives_its_fixtures() {
    let path = gitconfig_file();
    let git = git_tree("gitconfig-lifecycle-git", &[("a.ts", "export {};")], true);
    let plain = plain_tree("gitconfig-lifecycle-plain", &[("b.ts", "export {};")]);
    drop(git);
    drop(plain);
    assert!(!path.exists(), "{} remains after every fixture was dropped", path.display());
}

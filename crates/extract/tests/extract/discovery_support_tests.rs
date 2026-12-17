// codechi:test rit
//! Lifecycle of the discovery fixtures from `temp_tree`: canonical, unique roots are cleaned up on drop and unwind,
//! overlapping fixtures remain usable, git reads an empty global config, and the process-named config path stays absent.

use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::process::Command;

use ::source_files::ScanConfig;

use crate::discovery_support::{make_repo, scan, temp_tree, write};

/// Process-specific config path checked for leaks; null-device configuration needs no file here.
fn gitconfig_file() -> PathBuf {
    std::env::temp_dir().join(format!("tessera-discovery-gitconfig-{}", std::process::id()))
}

#[test]
fn a_root_is_a_canonical_empty_folder() {
    let t = temp_tree("canonical");
    assert_eq!(fs::canonicalize(&t.root).unwrap(), t.root);
    assert!(fs::read_dir(&t.root).unwrap().next().is_none());
}

#[test]
fn two_fixtures_with_the_same_name_never_share_a_root() {
    let a = temp_tree("same-name");
    let b = temp_tree("same-name");
    write(&a.root, "only-in-a.ts", "export {};");
    assert_ne!(a.root, b.root);
    assert!(!b.root.join("only-in-a.ts").exists());
}

#[test]
fn dropping_a_fixture_removes_its_root_with_nested_contents() {
    let t = temp_tree("nested");
    write(&t.root, "deep/er/file.ts", "export {};");
    make_repo(&t.root.join("repo"));
    let root = t.root.clone();
    drop(t);
    assert!(!root.exists(), "{} survived its drop", root.display());
}

#[test]
fn a_panic_while_holding_a_fixture_removes_its_root() {
    let mut held = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let t = temp_tree("unwind");
        write(&t.root, "nested/file.ts", "export {};");
        held = Some(t.root.clone());
        panic!("the test body fails while holding its fixture");
    }));
    assert!(outcome.is_err());
    let root = held.expect("the body took its fixture before it panicked");
    assert!(!root.exists(), "{} survived the unwind", root.display());
}

#[test]
fn a_peer_unwinding_leaves_the_surviving_fixture_and_its_scan_intact() {
    let survivor = temp_tree("survivor");
    write(&survivor.root, "app.ts", "export const app = 1;");
    make_repo(&survivor.root);
    let mut peer_root = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let peer = temp_tree("peer");
        peer_root = Some(peer.root.clone());
        write(&peer.root, "peer.ts", "export {};");
        panic!("the peer fails while holding its fixture");
    }));
    assert!(outcome.is_err());
    let peer_root = peer_root.expect("the peer took its fixture before it panicked");
    assert!(!peer_root.exists(), "{} survived the peer's unwind", peer_root.display());
    assert_eq!(scan(&survivor.root, &ScanConfig::default()), ["app.ts"]);
}

#[test]
fn dropping_one_of_two_overlapping_fixtures_keeps_the_other_usable_with_git() {
    let first = temp_tree("overlap-first");
    let second = temp_tree("overlap-second");
    let first_root = first.root.clone();
    write(&first.root, "first.ts", "export {};");
    make_repo(&first.root);
    write(&second.root, "second.ts", "export {};");
    make_repo(&second.root);
    drop(first);
    assert!(!first_root.exists(), "{} survived its drop", first_root.display());
    assert_eq!(scan(&second.root, &ScanConfig::default()), ["second.ts"]);
}

#[test]
fn git_reads_no_global_config_through_a_fixture() {
    let t = temp_tree("global-config");
    let out = Command::new("git")
        .args(["config", "--global", "--list"])
        .current_dir(&t.root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.is_empty(), "{}", String::from_utf8_lossy(&out.stdout));
}

#[test]
fn no_git_config_file_outlives_its_fixtures() {
    let path = gitconfig_file();
    let t = temp_tree("gitconfig-lifecycle");
    drop(t);
    assert!(!path.exists(), "{} remains after every fixture was dropped", path.display());
}

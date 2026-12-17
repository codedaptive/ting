#![cfg(unix)]

use std::fs;
use std::path::PathBuf;

use shared::test_support::TempDir;
use repo_state_worktrees::{worktree_in_listing, ListingVerdict};

#[test]
fn listed_by_device_and_inode() {
    let dir = TempDir::new("worktree-in-listing");
    for folder in ["a", "b", "c\nd"] {
        fs::create_dir(dir.join(folder)).unwrap();
    }
    fs::write(dir.join("afile"), "").unwrap();
    std::os::unix::fs::symlink(dir.join("a"), dir.join("link")).unwrap();
    let missing = vec![dir.join("b"), dir.join("gone"), dir.join("afile/x")];
    let rows: [(&str, &str, Vec<PathBuf>, ListingVerdict); 8] = [
        (
            "same directory through a link",
            "a",
            vec![dir.join("b"), dir.join("link")],
            ListingVerdict::Listed,
        ),
        (
            "listed after an unchecked root",
            "a",
            vec![PathBuf::from("a"), dir.join("a")],
            ListingVerdict::Listed,
        ),
        ("missing roots skipped", "a", missing, ListingVerdict::NotListed),
        ("nothing listed", "a", vec![], ListingVerdict::NotListed),
        (
            "a relative root",
            "a",
            vec![PathBuf::from("b"), dir.join("b")],
            ListingVerdict::Unchecked,
        ),
        (
            "worktree missing",
            "gone",
            vec![dir.join("a")],
            ListingVerdict::Unchecked,
        ),
        (
            "line break in the worktree path",
            "c\nd",
            vec![dir.join("c\nd")],
            ListingVerdict::Unchecked,
        ),
        (
            "relative root, worktree also listed",
            "b",
            vec![dir.join("b"), PathBuf::from("b")],
            ListingVerdict::Listed,
        ),
    ];
    for (case, worktree, listed, expected) in rows {
        assert_eq!(worktree_in_listing(&dir.join(worktree), &listed), expected, "{case}");
    }
}

#[test]
fn a_prunable_checkout_does_not_hide_a_live_sibling() {
    let owner = TempDir::new("listing-prunable");
    let live = owner.join("live");
    fs::create_dir(&live).unwrap();
    let roots = [owner.join("gone"), live.clone()];
    assert_eq!(worktree_in_listing(&live, &roots), ListingVerdict::Listed);
}

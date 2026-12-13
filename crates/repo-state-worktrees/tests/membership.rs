#![cfg(unix)]

use std::fs;
use std::path::PathBuf;

use repo_state_git::git::temp_dir;
use repo_state_worktrees::{worktree_in_listing, ListingVerdict};

#[test]
fn listed_by_device_and_inode() {
    let dir = temp_dir("worktree-in-listing");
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
    use repo_state_git::fake_vcs::{sibling, FakeVcs};
    use repo_state_git::{list_git_worktrees, Revision};

    let owner = temp_dir("listing-prunable");
    let base = owner.to_path_buf();
    let live = base.join("live");
    let gone = base.join("gone");
    fs::create_dir(&live).unwrap();
    let tree = owner.subdir("live");
    assert_eq!(tree.as_ref(), live.as_path());
    let entries = vec![sibling(gone.clone(), None), sibling(live.clone(), Some(Revision("head".into())))];
    let vcs = FakeVcs {
        sibling_working_copies: Box::new(move |_| Ok(entries.clone())),
        ..Default::default()
    };
    let listing = list_git_worktrees(&vcs, &tree).unwrap();
    assert_eq!(listing[0].path, gone);
    assert_eq!(listing[0].head, None);
    assert_eq!(listing[1].head.as_deref(), Some("head"));
    let roots: Vec<_> = listing.into_iter().map(|entry| entry.path).collect();
    assert_eq!(worktree_in_listing(&tree, &roots), ListingVerdict::Listed);
    drop(tree);
    assert!(!base.exists());
}

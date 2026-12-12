// codechi:test zit
use std::fs;
use std::path::PathBuf;

use super::{worktree_in_listing, ListingVerdict};
use crate::git::temp_dir;

#[test]
fn listed_by_device_and_inode() {
    let dir = temp_dir("worktree-in-listing");
    for folder in ["a", "b"] {
        fs::create_dir(dir.join(folder)).unwrap();
    }
    fs::write(dir.join("afile"), "").unwrap();
    let missing = vec![dir.join("b"), dir.join("gone"), dir.join("afile/x")];
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rows: Vec<(&str, &str, Vec<PathBuf>, ListingVerdict)> = vec![
        ("listed after an unchecked root", "a", vec![PathBuf::from("a"), dir.join("a")], ListingVerdict::Listed),
        ("missing roots skipped", "a", missing, ListingVerdict::NotListed),
        ("nothing listed", "a", vec![], ListingVerdict::NotListed),
        ("a relative root", "a", vec![PathBuf::from("b"), dir.join("b")], ListingVerdict::Unchecked),
        ("worktree missing", "gone", vec![dir.join("a")], ListingVerdict::Unchecked),
        ("line break in the worktree path", "c\nd", vec![dir.join("c\nd")], ListingVerdict::Unchecked),
        ("relative root, worktree also listed", "b", vec![dir.join("b"), PathBuf::from("b")], ListingVerdict::Listed),
    ];
    #[cfg(unix)]
    {
        fs::create_dir(dir.join("c\nd")).unwrap();
        std::os::unix::fs::symlink(dir.join("a"), dir.join("link")).unwrap();
        rows.push(("same directory through a link", "a", vec![dir.join("b"), dir.join("link")], ListingVerdict::Listed));
    }
    for (case, worktree, listed, expected) in rows {
        assert_eq!(worktree_in_listing(&dir.join(worktree), &listed), expected, "{case}");
    }
}

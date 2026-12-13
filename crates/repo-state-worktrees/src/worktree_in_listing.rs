//! `worktree_in_listing`: whether a worktree is one of the roots git listed, by directory identity (device and
//! inode on unix, the canonical path case folded elsewhere).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::directory_identity::{same_identity, DirectoryIdentity};
use super::identity_of::identity_of;
use super::ListingVerdict;

/// The identity half of the fork's `verdictFromListing` (teardown.ts:296-335, fork 4fdda779). `Listed` when a
/// root in `listed` is the same directory as `worktree` (links followed; same device and inode on unix, same
/// canonical path case folded elsewhere); `NotListed` when none is and every root was checked; `Unchecked`
/// otherwise. A root is checked when it is absolute and its stat succeeds with an identity (on unix, a nonzero
/// inode) or fails because nothing is at it (a prunable entry), which counts as not the same directory. Any other
/// root (not absolute, another stat failure, on unix inode 0) is unchecked. `worktree` gives `Unchecked` when its
/// identity cannot be read (any stat failure, or on unix inode 0) and when a line break is in its path, since git's
/// porcelain listing cannot carry one.
/// Off unix the identity is the path, so a worktree removed and recreated at the same path reads `Listed` and is kept,
/// not torn down.
pub fn worktree_in_listing(worktree: &Path, listed: &[PathBuf]) -> ListingVerdict {
    if worktree.as_os_str().as_encoded_bytes().iter().any(|b| matches!(b, b'\r' | b'\n')) {
        return ListingVerdict::Unchecked;
    }
    let Ok(Some(own)) = identity_of(worktree) else {
        return ListingVerdict::Unchecked;
    };
    let mut unchecked = false;
    for entry in listed {
        match is_same_directory(entry, &own) {
            Some(true) => return ListingVerdict::Listed,
            Some(false) => {}
            None => unchecked = true,
        }
    }
    if unchecked {
        ListingVerdict::Unchecked
    } else {
        ListingVerdict::NotListed
    }
}

/// Whether `entry` is the directory `own` identifies; `Some(false)` when nothing is at `entry`, `None` when it
/// cannot be checked.
fn is_same_directory(entry: &Path, own: &DirectoryIdentity) -> Option<bool> {
    if !entry.is_absolute() {
        return None;
    }
    match identity_of(entry) {
        Err(err) => matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory).then_some(false),
        Ok(id) => id.map(|id| same_identity(&id, own)),
    }
}

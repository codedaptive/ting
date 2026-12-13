//! `ListingVerdict`: whether a worktree is among the roots git listed for its repository.

/// The identity half of the fork's `verdictFromListing` (teardown.ts:296-335, fork 4fdda779), as
/// `worktree_in_listing` answers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListingVerdict {
    /// A listed root is the same directory as the worktree (same device and inode on unix, same canonical path case
    /// folded elsewhere).
    Listed,
    /// Every listed root was checked and none is the worktree.
    NotListed,
    /// No listed root is the worktree, but the worktree or some root could not be checked.
    Unchecked,
}

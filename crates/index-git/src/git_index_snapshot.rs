//! `GitIndexSnapshot`: the git state taken before a build or a sync reads any file.

/// What `begin_git_index_state` saw, for `finish_git_index_state` (the fork's `{ head, stamp, dirty }`), and whether
/// the stored state is still to be cleared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitIndexSnapshot {
    /// HEAD's commit, empty outside git or before the first commit.
    pub head: String,
    /// The commit the index was stamped with before this write, empty when none.
    pub stamp: String,
    /// The uncommitted paths this write may index (for a partial write, the trusted stored set plus git's paths);
    /// `None` when git could not say, which makes `finish_git_index_state` record nothing.
    pub dirty: Option<Vec<String>>,
    /// Whether the stored commit or dirty set is to be emptied, under the pairs `finish_git_index_state` returns, in
    /// the write's finish (a cold build clears it under its caller's mark before its first row instead): set by
    /// every start but a partial one with a trusted stored set and an answer from `vcs`, when either key holds a
    /// value.
    pub clear: bool,
}

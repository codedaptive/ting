//! `RevisionMove`: the revision an index recorded and the folder's checked-out revision, when they differ.
//! No sibling test: a plain struct with no behaviour. `revision_moved_tests.rs` proves the values `revision_moved`
//! fills in.

/// The top layer's recorded revision (`recorded`, empty while a full write is in flight) and the folder's `HEAD`
/// (`head`), as full ids, trimmed, read when they differ (server spec rule 55). `head` is `None` when the folder has no
/// revision: its `HEAD` cannot be read (an unborn branch, a folder not in a repository) or is blank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionMove {
    pub recorded: String,
    pub head: Option<String>,
}

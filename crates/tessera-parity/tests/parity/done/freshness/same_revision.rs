//! Whether a printed revision names a commit.

/// The fewest hex digits a printed revision may have and still name one commit, git's default short form.
const SHORTEST: usize = 7;

/// True when `printed` (an answer's revision) and `commit` (a full or short hash) name the same commit: both have at
/// least seven characters and one is a prefix of the other, whichever way the product shortens it.
pub fn same_revision(printed: &str, commit: &str) -> bool {
    printed.len() >= SHORTEST
        && commit.len() >= SHORTEST
        && (printed.starts_with(commit) || commit.starts_with(printed))
}

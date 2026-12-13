//! What a Done 9 source site asks of version control.

/// The kind of a source line that may ask version control a question outside ccvcslib.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteKind {
    /// A `Command::new("git")`: a git child process.
    Spawn,
    /// A use of the git2 library.
    Git2,
    /// A use of the gix library.
    Gix,
    /// A `.git` path token: a read of a git folder, or a name test on a path.
    DotGit,
    /// A git folder's state file named in a path (`join("HEAD")`, `join("refs")`, ...) or a `.git` pointer's
    /// content (`"gitdir:`): a read of version control's state.
    GitState,
}

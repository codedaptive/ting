use ccvcslib::{GitVcs, Vcs};

/// Use the lifecycle environment for repository reads.
pub fn default_vcs() -> impl Vcs {
    GitVcs::default()
}

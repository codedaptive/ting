use ccvcslib::{GitVcs, Vcs};

pub fn default_vcs() -> impl Vcs {
    GitVcs::default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchKind {
    Filesystem,
    Vcs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchGate {
    Auto,
    Filesystem,
    Vcs,
}

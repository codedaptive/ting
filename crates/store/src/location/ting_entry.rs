#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TingEntry {
    File,
    StoreSide,
    Store,
    Key,
    Gitignore,
    Lock,
    ScratchFolder,
}

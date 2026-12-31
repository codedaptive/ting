#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TingEntry {
    File,
    Store,
    StoreSide,
    Lock,
    Key,
    Gitignore,
    ScratchFolder,
}

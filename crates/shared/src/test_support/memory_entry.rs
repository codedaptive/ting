use std::path::PathBuf;

pub(super) enum MemoryEntry {
    File(Vec<u8>),
    Dir,
    Link(PathBuf),
    Other,
}

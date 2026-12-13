//! One file of a root's index state folder, as `bin/done-6.sh` lists it.

/// One file under a root's `.ccting/` folder: its name relative to that folder, its size and its content hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateFile {
    /// The file's path relative to the `.ccting/` folder, like `ccting.db`.
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// The sha256 of its content, in hex.
    pub sha256: String,
}

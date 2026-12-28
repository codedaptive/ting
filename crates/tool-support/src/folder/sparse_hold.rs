use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum SparseHold {
    Held,
    LeftOut(PathBuf),
    Unknown,
}

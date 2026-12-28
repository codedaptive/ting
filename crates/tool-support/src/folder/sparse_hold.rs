use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SparseHold {
    Held,
    LeftOut(PathBuf),
    Unknown,
}

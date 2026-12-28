use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SparseTop {
    Held,
    Unknown,
    Under { top: PathBuf, prefix: String },
}

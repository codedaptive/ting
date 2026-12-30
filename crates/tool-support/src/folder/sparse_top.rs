use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum SparseTop {
    Held,
    Unknown,
    Under { top: PathBuf, prefix: String, left_out: Option<HashSet<String>> },
}

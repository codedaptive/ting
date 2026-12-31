use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaultLogTarget {
    Named(PathBuf),
    Own(PathBuf),
}

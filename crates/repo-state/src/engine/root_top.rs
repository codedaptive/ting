use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootTop {
    Held,
    Unknown,
    Under { top: PathBuf, prefix: String },
}

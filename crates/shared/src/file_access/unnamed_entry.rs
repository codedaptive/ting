use super::{EntryKind, LinkTarget};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnnamedEntry {
    pub kind: EntryKind,
    pub extension: Option<Vec<u8>>,
    pub target: Option<LinkTarget>,
    pub lossy_name: String,
}

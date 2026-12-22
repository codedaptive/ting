use super::{DirEntry, UnnamedEntry};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DirListing {
    pub entries: Vec<DirEntry>,
    pub unnamed: Vec<UnnamedEntry>,
}

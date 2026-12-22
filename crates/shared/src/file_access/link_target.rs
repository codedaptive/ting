use super::EntryKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LinkTarget {
    Followed(EntryKind),
    Broken,
    CannotFollow,
}

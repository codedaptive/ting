use super::Unread;

#[derive(Debug, PartialEq, Eq)]
pub enum SparseRead {
    Disk,
    View(Unread),
    Unread(Unread),
}

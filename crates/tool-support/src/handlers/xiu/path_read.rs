use super::Unread;

#[derive(Debug, PartialEq, Eq)]
pub enum PathRead {
    Folder,
    View(Option<Vec<u8>>),
    Unread(Unread),
}

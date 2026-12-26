use crate::FileSourceError;

pub(crate) fn revision_cannot_follow(rel: &str) -> FileSourceError {
    FileSourceError::Io(format!("cannot follow the link {rel} at the revision"))
}

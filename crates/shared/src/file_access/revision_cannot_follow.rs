use crate::FileSourceError;

pub(crate) fn revision_cannot_follow(rel: &[u8]) -> FileSourceError {
    FileSourceError::Io(format!("cannot follow the link {} at the revision", String::from_utf8_lossy(rel)))
}

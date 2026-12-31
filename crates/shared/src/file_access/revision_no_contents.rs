use crate::FileSourceError;

pub(crate) fn revision_no_contents(rel: &[u8]) -> FileSourceError {
    FileSourceError::Io(format!("no stored contents for {}", String::from_utf8_lossy(rel)))
}

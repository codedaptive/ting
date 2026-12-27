use ccvcslib::RevisionEntry;
use crate::FileSourceError;
use super::revision_entries::RevisionEntries;

pub(crate) fn revision_size(entries: &RevisionEntries, rel: &[u8]) -> Result<u64, FileSourceError> {
    entries.get(rel).and_then(RevisionEntry::size).ok_or_else(|| {
        FileSourceError::Io(format!("no size for {} at the revision", String::from_utf8_lossy(rel)))
    })
}

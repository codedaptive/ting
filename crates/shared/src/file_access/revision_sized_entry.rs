use ccvcslib::RevisionEntry;
use crate::FileSourceError;
use super::revision_entries::RevisionEntries;
use super::revision_size::revision_size;

pub(crate) fn revision_sized_entry<'e>(
    entries: &'e RevisionEntries, rel: &[u8],
) -> Result<(&'e RevisionEntry, u64), FileSourceError> {
    let entry = entries.get(rel).ok_or(FileSourceError::NotFound)?;
    Ok((entry, revision_size(entries, rel)?))
}

use ccvcslib::RevisionEntryKind;
use super::revision_entries::RevisionEntries;

pub(crate) fn revision_kind(entries: &RevisionEntries, rel: &[u8]) -> Option<RevisionEntryKind> {
    if rel.is_empty() {
        return Some(RevisionEntryKind::Folder);
    }
    if let Some(entry) = entries.get(rel) {
        return Some(entry.kind());
    }
    let prefix = [rel, b"/"].concat();
    let (first, _) = entries.range(prefix.clone()..).next()?;
    first.starts_with(&prefix).then_some(RevisionEntryKind::Folder)
}

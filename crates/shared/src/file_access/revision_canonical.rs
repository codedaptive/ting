use std::path::{Path, PathBuf};

use ccvcslib::RevisionEntryKind;
use crate::FileSource;
use crate::FileSourceError::{self, NotFound};
use super::raw_path::raw_path;
use super::revision_cannot_follow::revision_cannot_follow;
use super::revision_entries::RevisionEntries;
use super::revision_kind::revision_kind;

pub(crate) fn revision_canonical(
    entries: &RevisionEntries, root: &Path, rel: &[u8], held: Option<&dyn FileSource>,
) -> Result<PathBuf, FileSourceError> {
    let ends = rel.iter().enumerate().filter(|&(_, &b)| b == b'/').map(|(i, _)| i).chain([rel.len()]);
    for end in ends {
        let prefix = &rel[..end];
        match revision_kind(entries, prefix).ok_or(NotFound)? {
            RevisionEntryKind::Link => return Err(revision_cannot_follow(prefix)),
            RevisionEntryKind::Folder => (),
            _ if end < rel.len() => return Err(NotFound),
            _ => (),
        }
    }
    let mut canonical = match held {
        Some(source) => source.canonicalize(root)?,
        None => root.to_path_buf(),
    };
    for segment in rel.split(|&byte| byte == b'/').filter(|s| !s.is_empty()) {
        canonical = raw_path(&canonical, segment);
    }
    Ok(canonical)
}

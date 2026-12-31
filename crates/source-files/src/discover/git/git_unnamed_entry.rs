use std::path::Path;

use super::GitUnnamed;
use crate::discover::normalize_path;
use ::shared::{EntryKind, UnnamedEntry};

pub(in crate::discover) fn git_unnamed_entry(
    repo_dir: &Path,
    prefix: &str,
    rel: &Path,
    folder: bool,
) -> Option<GitUnnamed> {
    let mut parent = prefix.to_owned();
    let mut raw = repo_dir.to_path_buf();
    let mut parts = rel.iter();
    while let Some(part) = parts.next() {
        raw.push(part);
        if let Some(name) = part.to_str() {
            parent.push_str(name);
            parent.push('/');
            continue;
        }
        let kind = if folder || parts.next().is_some() { EntryKind::Directory } else { EntryKind::File };
        let entry = UnnamedEntry::new(&raw, kind, part.to_string_lossy().into_owned(), None);
        return Some(GitUnnamed { parent: normalize_path(&parent), raw, entry });
    }
    None
}

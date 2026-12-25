use std::collections::BTreeMap;
use std::path::Path;

use super::commit_file::CommitFile;
use super::commit_listing::CommitListing;
use super::linked_file::linked_file;
use super::path_stays_inside::path_stays_inside;
use crate::{Revision, RevisionEntryKind, Vcs, VcsError};

const MAX_LINK_TEXT_BYTES: usize = 4096;

pub(super) fn list_commit(vcs: &dyn Vcs, dir: &Path, commit: &Revision) -> Result<CommitListing, VcsError> {
    let mut files = BTreeMap::new();
    let mut links = Vec::new();
    for entry in vcs.files_at_revision(dir, commit)? {
        let Ok(path) = String::from_utf8(entry.path_bytes().to_vec()) else { continue };
        if !path_stays_inside(&path) {
            continue;
        }
        match entry.kind() {
            RevisionEntryKind::File | RevisionEntryKind::ExecutableFile => {
                files.insert(path, CommitFile { size: entry.size(), id: entry.id });
            }
            RevisionEntryKind::Link => links.push((path, entry.id)),
            RevisionEntryKind::NestedRepository | RevisionEntryKind::Folder => {}
        }
    }
    let texts = link_texts(vcs, dir, links)?;
    let is_file = |path: &str| files.contains_key(path);
    let links =
        texts.keys().filter_map(|link| Some((link.clone(), linked_file(link, &texts, &is_file)?))).collect();
    Ok(CommitListing { files, links })
}

fn link_texts(vcs: &dyn Vcs, dir: &Path, links: Vec<(String, String)>) -> Result<BTreeMap<String, String>, VcsError> {
    if links.is_empty() {
        return Ok(BTreeMap::new());
    }
    let (paths, ids): (Vec<String>, Vec<String>) = links.into_iter().unzip();
    let texts = vcs.stored_contents_up_to(dir, &ids, MAX_LINK_TEXT_BYTES as u64 + 1)?;
    Ok(paths
        .into_iter()
        .zip(texts)
        .filter(|(_, text)| text.len() <= MAX_LINK_TEXT_BYTES)
        .filter_map(|(path, text)| Some((path, String::from_utf8(text).ok()?)))
        .collect())
}

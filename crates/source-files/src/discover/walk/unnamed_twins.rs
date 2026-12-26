use std::path::{Path, PathBuf};

use super::unnamed_match::UnnamedMatch;
use super::unnamed_twin::unnamed_twin;
use crate::discover::{normalize_path, relative_path};
use ::shared::UnnamedEntry;

pub(super) fn unnamed_twins<'a>(
    root: &Path,
    dir: &'a Path,
    entries: &'a [UnnamedEntry],
    raw: &'a [(UnnamedEntry, PathBuf)],
) -> impl Iterator<Item = UnnamedMatch> + 'a {
    let parent = relative_path(root, dir).map(|rel| format!("{}/", rel.trim_end_matches('/'))).unwrap_or_default();
    entries.iter().enumerate().filter_map(move |(index, entry)| {
        let (classification, kind) = unnamed_twin(Path::new(&parent), index, entry)?;
        Some(UnnamedMatch {
            path: dir.join(&entry.lossy_name),
            raw: raw.get(index).filter(|(candidate, _)| candidate == entry).map(|(_, path)| path.clone()),
            kind,
            classification: classification.map(|path| normalize_path(&path.to_string_lossy())),
            key: (parent.clone(), index),
        })
    })
}

use std::path::{Path, PathBuf};

use ::shared::{EntryKind, LinkTarget, UnnamedEntry};

pub(in crate::discover) fn unnamed_twin(
    dir: &Path,
    index: usize,
    entry: &UnnamedEntry,
) -> Option<(Option<PathBuf>, EntryKind)> {
    let kind = match entry.target {
        Some(LinkTarget::Followed(kind)) => kind,
        Some(LinkTarget::Broken | LinkTarget::CannotFollow) => return None,
        None => entry.kind,
    };
    let kind = match kind {
        EntryKind::Other => return None,
        EntryKind::Symlink => EntryKind::File,
        _ => kind,
    };
    let mut name = format!("\u{FFFD}{index}");
    if let Some(bytes) = entry.extension.as_deref() {
        let Ok(extension) = std::str::from_utf8(bytes) else {
            return Some((None, kind));
        };
        name.push('.');
        name.push_str(extension);
    }
    Some((Some(dir.join(name)), kind))
}

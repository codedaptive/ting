use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs, WorkTreeState};
use ::shared::git::default_vcs;

use super::{
    is_partial_folder, jj_folder_prefixes, prefixes_hold, sparse_hold_of, sparse_top_of, SparseHold,
};

pub fn is_outside_folder(root: &Path, path: &str) -> bool {
    let forward = path.replace('\\', "/");
    let relative = relative_to(root, &forward);
    if relative.is_empty() || root.join(relative).exists() || !is_partial_folder(root) {
        return false;
    }
    let vcs = default_vcs();
    matches!(
        vcs.own_repository(root),
        Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy)
    ) && index_path(relative).is_some_and(|normalised| {
        vcs.tracks_path(root, &normalised).unwrap_or(false)
            && sparse_set_leaves_out(&vcs, root, &normalised)
    })
}

fn sparse_set_leaves_out(vcs: &(impl Vcs + ?Sized), root: &Path, path: &str) -> bool {
    if let Some(prefixes) = jj_folder_prefixes(root) {
        return !prefixes_hold(&prefixes, path)
            && !prefixes.iter().any(|prefix| Path::new(prefix).starts_with(path));
    }
    let top = sparse_top_of(vcs, root);
    let leaves_out =
        |asked: &str| matches!(sparse_hold_of(vcs, &top, asked), SparseHold::LeftOut(_));
    leaves_out(path)
        || leaves_out(&format!("{path}/")) && tracks_folder(vcs, root, path)
        || skip_worktree_leaves_out(vcs, root, path)
}

fn skip_worktree_leaves_out(vcs: &(impl Vcs + ?Sized), root: &Path, path: &str) -> bool {
    vcs.sparse_watch_paths(root).is_ok_and(|watched| {
        watched
            .first()
            .is_some_and(|patterns| !patterns.ends_with("info/sparse-checkout"))
    }) && vcs.tracked_entries(root).is_ok_and(|entries| {
        entries.iter().any(|entry| {
            entry.state == WorkTreeState::LeftOut && entry.path == Path::new(path)
        })
    })
}

fn tracks_folder(vcs: &(impl Vcs + ?Sized), root: &Path, path: &str) -> bool {
    vcs.index_entries(root).is_ok_and(|entries| {
        entries
            .iter()
            .any(|entry| entry.path != Path::new(path) && entry.path.starts_with(path))
    })
}

/// `relative` as an index path: its `/`-separated parts with empty and `.` parts dropped, joined with `/`. None when
/// a part is `..` (no index entry holds one, so such a path is tracked nowhere) or no part is left.
pub(super) fn index_path(relative: &str) -> Option<String> {
    let parts: Vec<&str> = relative
        .split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect();
    if parts.is_empty() || parts.contains(&"..") {
        return None;
    }
    Some(parts.join("/"))
}

fn relative_to<'a>(root: &Path, path: &'a str) -> &'a str {
    let as_path = Path::new(path);
    let mut rest = as_path
        .strip_prefix(root)
        .ok()
        .or_else(|| as_path.strip_prefix(root.canonicalize().ok()?).ok())
        .and_then(Path::to_str)
        .unwrap_or(path);
    while let Some(next) = rest.strip_prefix("./").or_else(|| rest.strip_prefix('/')) {
        rest = next;
    }
    rest
}

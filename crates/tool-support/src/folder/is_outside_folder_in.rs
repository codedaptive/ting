use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs};
use ::shared::git::default_vcs;

use super::{is_partial_folder, jj_folder_prefixes, prefixes_hold, SparseTop};

pub fn is_outside_folder_in(root: &Path, top: &SparseTop, path: &str) -> bool {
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
            && sparse_set_leaves_out(root, top, &normalised)
    })
}

fn sparse_set_leaves_out(root: &Path, top: &SparseTop, path: &str) -> bool {
    if let Some(prefixes) = jj_folder_prefixes(root) {
        return !prefixes_hold(&prefixes, path)
            && !prefixes.iter().any(|prefix| Path::new(prefix).starts_with(path));
    }
    let SparseTop::Under { left_out: Some(left_out), .. } = top else {
        return false;
    };
    let folder = format!("{path}/");
    left_out
        .iter()
        .any(|left_out| left_out == path || left_out.starts_with(&folder))
}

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

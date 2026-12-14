//! `is_outside_folder`: whether a path argument lies outside a partial folder.

use std::path::Path;

use ::ccvcslib::{OwnRepository, Vcs};

use crate::is_partial_folder;

/// Whether `path`, a tool's path argument, lies outside the partial folder at `root`: it is not on disk under
/// `root`, the folder is partial, `root` holds a repository entry of its own (`Vcs::own_repository` is `Embedded` or
/// `OtherWorkingCopy`), and its index tracks the path itself or a path under it as a folder (`Vcs::tracks_path`,
/// paths from the working copy's top, which is `root`, whole parts only), so a typo or a path that exists nowhere is
/// not called outside. A folder with no repository entry of its own (jj-only, or nested in another repository) calls
/// nothing outside: git would answer from the enclosing repository, whose paths are not `root`'s. The path is read
/// the way users write it: `\` as `/`, an absolute path under `root` (as given or canonicalized) made relative, then
/// leading `./` and `/` dropped. It is then normalised for the index (`index_path`), because `tracks_path` refuses a
/// path with an empty, `.` or `..` part. An empty path is never outside. The checks run cheapest first: a path present
/// in the folder costs one stat; a miss in a partial git folder costs the `is_partial_folder` read and one bounded
/// `git ls-files` of the one path.
pub fn is_outside_folder(vcs: &dyn Vcs, sources: &dyn source_api::SourceRead, root: &Path, path: &str) -> bool {
    let forward = path.replace('\\', "/");
    let relative = relative_to(sources, root, &forward);
    if relative.is_empty() || sources.exists(&root.join(relative)) || !is_partial_folder(vcs, sources, root) {
        return false;
    }
    matches!(vcs.own_repository(root), Ok(OwnRepository::Embedded | OwnRepository::OtherWorkingCopy))
        && index_path(relative).is_some_and(|normalised| vcs.tracks_path(root, &normalised).unwrap_or(false))
}

/// `relative` as an index path: its `/`-separated parts with empty and `.` parts dropped, joined with `/`. None when
/// a part is `..` (no index entry holds one, so such a path is tracked nowhere) or no part is left.
pub(super) fn index_path(relative: &str) -> Option<String> {
    let parts: Vec<&str> = relative.split('/').filter(|part| !part.is_empty() && *part != ".").collect();
    if parts.is_empty() || parts.contains(&"..") {
        return None;
    }
    Some(parts.join("/"))
}

fn relative_to<'a>(sources: &dyn source_api::SourceRead, root: &Path, path: &'a str) -> &'a str {
    let as_path = Path::new(path);
    let mut rest = as_path
        .strip_prefix(root)
        .ok()
        .or_else(|| as_path.strip_prefix(sources.path_within_root(root, ".")?).ok())
        .and_then(Path::to_str)
        .unwrap_or(path);
    while let Some(next) = rest.strip_prefix("./").or_else(|| rest.strip_prefix('/')) {
        rest = next;
    }
    rest
}

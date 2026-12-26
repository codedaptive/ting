use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::HeldVerdict::{self, Held, NotHeld, Unknown};
use ::shared::FileSource;
use ::source_files::DiskFileSource;
use ::vcs::VcsError;

pub(super) fn git_holds(
    root: PathBuf,
    sparse: Result<bool, VcsError>,
    left_out: HashSet<String>,
    sparse_leaves_out: impl Fn(&Path, &str) -> Result<bool, VcsError>,
) -> impl Fn(&str) -> HeldVerdict {
    let folders: HashSet<String> = left_out
        .iter()
        .flat_map(|path| path.match_indices('/').map(move |(end, _)| path[..end].to_owned()))
        .collect();
    move |rel| {
        match sparse {
            Ok(false) => return Held,
            Err(_) => return Unknown,
            Ok(true) => {}
        }
        let folder = rel.ends_with('/');
        let rel = rel.strip_suffix('/').unwrap_or(rel);
        if rel.is_empty() {
            return Held;
        }
        let asked = if folder || folders.contains(rel) || DiskFileSource.is_dir(&root.join(rel)) {
            &format!("{rel}/")
        } else {
            rel
        };
        match sparse_leaves_out(&root, asked) {
            Err(_) => Unknown,
            Ok(false) if !left_out.contains(rel) => Held,
            Ok(_) => NotHeld,
        }
    }
}

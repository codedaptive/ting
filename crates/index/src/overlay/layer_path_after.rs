use std::io::ErrorKind;
use std::path::Path;

use ::repo_state::{Revision, Vcs};

pub(super) fn layer_path_after(
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
    path: &str,
) -> Option<String> {
    match std::fs::read_to_string(folder.join(path)) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            vcs.file_at_revision(folder, base, path).ok().flatten()
        }
        Err(_) => None,
    }
}

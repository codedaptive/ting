use std::path::Path;

use ::repo_state::{root_prefix, Revision, Vcs};

pub(super) fn layer_path_after(
    vcs: &dyn Vcs,
    folder: &Path,
    head: &Revision,
    path: &str,
    left_out: bool,
) -> Option<String> {
    if !left_out {
        return std::fs::read_to_string(folder.join(path)).ok();
    }
    let (top, prefix) = root_prefix(vcs, folder).unwrap_or_else(|| (folder.to_owned(), String::new()));
    vcs.file_at_revision(&top, head, &format!("{prefix}{path}")).ok().flatten()
}

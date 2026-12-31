use super::admit::Admit;
use ::shared::git::resolve_path;
use std::path::{Path, PathBuf};

pub(crate) fn nearest_index_root_probed(
    path: &Path,
    admits: &dyn Fn(&Path) -> Admit,
) -> Result<Option<PathBuf>, PathBuf> {
    let resolved = resolve_path(
        &std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
        path,
    );
    for dir in resolved.ancestors() {
        match admits(dir) {
            Admit::Index => return Ok(Some(dir.to_path_buf())),
            Admit::Skip => {}
            Admit::Stop => return Err(dir.to_path_buf()),
        }
    }
    Ok(None)
}

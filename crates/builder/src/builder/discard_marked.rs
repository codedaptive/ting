use std::path::Path;

use crate::registry::drop_marker;
use crate::seed::discard_index_files;

pub(super) fn discard_marked(state_dir: &Path, root: &Path, folder: Option<&str>) -> std::io::Result<()> {
    let marker = drop_marker(state_dir, root);
    if marker.try_exists()? && std::fs::read_to_string(&marker)? == folder.unwrap_or_default() {
        discard_index_files(root, folder)?;
        std::fs::remove_file(marker)?;
    }
    Ok(())
}

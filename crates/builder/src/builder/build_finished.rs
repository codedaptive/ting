use std::path::Path;

use super::unfinished_base::unfinished_base;

pub fn build_finished(state_dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    let key = (root.to_string_lossy().into_owned(), folder.map(str::to_owned));
    unfinished_base(state_dir, &key).is_none()
}

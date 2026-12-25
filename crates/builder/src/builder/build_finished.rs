use std::path::Path;

use super::unfinished_base::unfinished_base;
use crate::queue::BaseNeed;

pub fn build_finished(state_dir: &Path, root: &Path, folder: Option<&str>) -> bool {
    let key = (root.to_string_lossy().into_owned(), folder.map(str::to_owned));
    !matches!(unfinished_base(state_dir, &key), Some(BaseNeed::Build(_)))
}

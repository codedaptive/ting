use std::path::Path;

use crate::BuildSize;
use ::repo_state::{root_has_fewer_files_than, Vcs};

const SMALL_ROOT_FILES: usize = 1_000;

pub(super) fn build_size_of(vcs: &dyn Vcs, root: &Path) -> BuildSize {
    if root_has_fewer_files_than(vcs, root, SMALL_ROOT_FILES) {
        BuildSize::Small
    } else {
        BuildSize::Large
    }
}

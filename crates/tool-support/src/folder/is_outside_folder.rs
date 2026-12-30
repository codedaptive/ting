use std::path::Path;

use ::shared::git::default_vcs;

use super::{is_outside_folder_in, sparse_top_of};

pub fn is_outside_folder(root: &Path, path: &str) -> bool {
    is_outside_folder_in(root, &sparse_top_of(&default_vcs(), root), path)
}

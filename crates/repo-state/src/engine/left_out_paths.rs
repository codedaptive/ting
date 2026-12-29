use std::collections::HashSet;
use std::path::Path;

use crate::{read_left_out_paths, Vcs};

pub fn left_out_paths(vcs: &dyn Vcs, root: &Path) -> HashSet<String> {
    read_left_out_paths(vcs, root).unwrap_or_default()
}

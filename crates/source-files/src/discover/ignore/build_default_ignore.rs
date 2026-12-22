use std::path::Path;

use crate::discover::build_default_ignore_with;
use crate::discover::DefaultIgnore;
use shared::git::default_vcs;

pub fn build_default_ignore(root: &Path) -> DefaultIgnore {
    build_default_ignore_with(&default_vcs(), &crate::DiskFileSource, root)
}

//! Test support: a root's canonical spelling as the registry stores it.

use ::shared::git::canonical_path;
use std::path::Path;

pub fn root_string(root: &Path) -> String {
    canonical_path(root).to_string_lossy().into_owned()
}

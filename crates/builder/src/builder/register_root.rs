use std::path::Path;

use crate::registry::RegisteredProject;
use ::shared::git::canonical_path;

pub(super) fn register_root(root: &str) -> RegisteredProject {
    RegisteredProject {
        root: canonical_path(Path::new(root)).to_string_lossy().into_owned(),
        common_dir: None,
        flags: 0,
        registered_at: String::new(),
        seed_nonce: None,
    }
}

use std::collections::HashSet;
use std::path::Path;

use crate::folder::is_absent;

pub(super) fn note_gone_root(gone_roots: &mut HashSet<String>, root: &str) {
    if is_absent(Path::new(root)) {
        gone_roots.insert(root.to_owned());
    }
}

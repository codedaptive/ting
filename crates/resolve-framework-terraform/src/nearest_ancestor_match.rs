//! `nearest_ancestor_match` (fork 4fdda779 src/resolution/frameworks/terraform.ts:115-122).

use ::resolve_base_paths::dir_of;
use crate::parent_of::parent_of;
use ::shared_model::Node;

/// The first candidate declared in the nearest directory above `ref_dir` (exclusive), walking up to the root.
pub(crate) fn nearest_ancestor_match<'a>(candidates: &'a [Node], ref_dir: &str) -> Option<&'a Node> {
    let mut dir = parent_of(ref_dir);
    while let Some(current) = dir {
        if let Some(found) = candidates.iter().find(|c| dir_of(&c.file_path) == current) {
            return Some(found);
        }
        dir = parent_of(current);
    }
    None
}

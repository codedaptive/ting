//! `failed_reference_sites`: the file path and line of each failed reference row, for the unlinked-callers note.

use shared_model::{Node, UnresolvedReference};

/// Each row's site, sorted by path then line. The path is the reference's own file, or its from-node's when that is
/// absent or empty.
pub(crate) fn failed_reference_sites(rows: Vec<(UnresolvedReference, Node)>) -> Vec<(String, u32)> {
    let mut sites: Vec<(String, u32)> = rows
        .into_iter()
        .map(|(r, from)| (r.file_path.filter(|p| !p.is_empty()).unwrap_or(from.file_path), r.line))
        .collect();
    sites.sort();
    sites
}

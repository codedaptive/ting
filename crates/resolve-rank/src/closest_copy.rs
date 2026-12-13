//! `closest_copy`: among copies of one symbol, the one nearest the reference.

use crate::shared_dir_depth::shared_dir_depth;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// When every candidate is a copy of the same symbol (same qualified name, kind and file basename, as when a module
/// is duplicated under another source root), the copy whose file shares the longest directory prefix with the
/// reference: the one in the caller's own module. `None` when the candidates are not all copies or no copy is
/// uniquely closest.
pub(crate) fn closest_copy<'a>(r: &UnresolvedRef, candidates: &[&'a Node]) -> Option<&'a Node> {
    let first = *candidates.first()?;
    if candidates.len() < 2 {
        return None;
    }
    let base = basename(&first.file_path);
    let mut best: Option<&'a Node> = None;
    let mut best_depth: Option<usize> = None;
    let mut unique = false;
    for &c in candidates {
        if c.qualified_name != first.qualified_name
            || c.kind != first.kind
            || basename(&c.file_path) != base
        {
            return None;
        }
        let depth = shared_dir_depth(&r.file_path, &c.file_path);
        match best_depth {
            Some(d) if depth < d => {}
            Some(d) if depth == d => unique = false,
            _ => {
                best_depth = Some(depth);
                best = Some(c);
                unique = true;
            }
        }
    }
    if unique {
        best
    } else {
        None
    }
}

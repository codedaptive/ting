//! `kept_target_names`: which target names `resolution_edges_by_target_name` returns, in the fork's order.

use std::collections::{BTreeMap, HashSet};

/// The fork's `SQLITE_PARAM_CHUNK_SIZE`: `getResolutionEdgesByTargetName` counts and loads names 500 at a time, and
/// that chunking, not a sort, decides the order of its result. Ting's own reads chunk at `IN_CHUNK`.
const FORK_NAME_CHUNK: usize = 500;

/// The names of `names` (first occurrence kept, repeats dropped) whose `counts` entry exists and is at most
/// `ceiling`, in the order the fork returns their edges. Its pass 1 groups each 500-name chunk of the input by name
/// (so each chunk's kept names come out sorted, and a name with no counted edge has no row and is dropped); its
/// pass 2 reads each 500-name chunk of that kept list through a sorted `IN` list. So: the kept list, re-chunked by
/// 500, each chunk sorted byte-wise. Up to 500 names this is plain byte-wise order.
pub(in crate::database) fn kept_target_names(
    names: &[&str],
    counts: &BTreeMap<&str, usize>,
    ceiling: usize,
) -> Vec<String> {
    let mut seen = HashSet::new();
    let unique: Vec<&str> = names.iter().copied().filter(|n| seen.insert(*n)).collect();
    let mut kept: Vec<&str> = Vec::new();
    for chunk in unique.chunks(FORK_NAME_CHUNK) {
        let mut chunk: Vec<&str> = chunk
            .iter()
            .copied()
            .filter(|name| counts.get(name).is_some_and(|count| *count <= ceiling))
            .collect();
        chunk.sort_unstable();
        kept.extend(chunk);
    }
    let mut order = Vec::with_capacity(kept.len());
    for chunk in kept.chunks(FORK_NAME_CHUNK) {
        let mut chunk = chunk.to_vec();
        chunk.sort_unstable();
        order.extend(chunk.into_iter().map(str::to_string));
    }
    order
}

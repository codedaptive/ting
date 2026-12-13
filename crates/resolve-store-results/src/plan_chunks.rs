//! `plan_chunks`: one batch cut into chunks for the workers, never inside a run between two references at one site.

use std::collections::HashMap;
use std::ops::Range;

use ::shared_model::UnresolvedReference;

/// Cuts `batch` into contiguous ranges, in order, covering `0..batch.len()` once.
///
/// Each run of consecutive references with the same `file_path` (two missing paths count as the same) is one piece
/// when it holds `max` or fewer, and is never split. A longer run is cut into atoms, each the shortest stretch after
/// which no reference shares (from-node, line, column) with a later one in the run. Greedy over the pieces: before
/// the first piece of a run is added, the open chunk is closed if it is not empty and the piece would take it past
/// `max`; a long run's later atoms skip that step; each piece is added whole, and the chunk closes once it holds
/// `max` or more, so a chunk may pass `max` by one piece. A `max` of 0 behaves as 1.
///
/// The fork's `resolveBatch` cuts fixed `CHUNK_SIZE` (500) slices regardless of file. Here no cut inside a run
/// separates two references at one (from-node, line, column), because that site keys the state a resolver carries
/// from one reference to another: RustMemo's `scoped`, `typed` and `chains` (keyed by `rust_scoped_key`: from-node,
/// name, kind, file, line, column) and the Swift type-member edges' repeat check (from-node, target, line, column);
/// the other memos are keyed by file, path, node id or name. A run boundary is always a place a cut may fall. A batch is read in
/// row-id order (`Store::pending_references_after`) and extraction writes a file's references together, so they form one
/// run and each site key is met on one worker, in the order a single resolver meets it. A reference queued again
/// later for its file (sync's rebind, `resurrect_ref_from_dropped_edge`) has a later row id and can form a run of its
/// own, which may land in another chunk.
pub fn plan_chunks(batch: &[UnresolvedReference], max: usize) -> Vec<Range<usize>> {
    let max = max.max(1);
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut run_start = 0;
    while run_start < batch.len() {
        let path = &batch[run_start].file_path;
        let run_end =
            run_start + batch[run_start..].iter().take_while(|r| &r.file_path == path).count();
        let ends = if run_end - run_start > max {
            atom_ends(&batch[run_start..run_end], run_start)
        } else {
            vec![run_end]
        };
        if run_start > start && ends[0] - start > max {
            chunks.push(start..run_start);
            start = run_start;
        }
        for end in ends {
            if end - start >= max {
                chunks.push(start..end);
                start = end;
            }
        }
        run_start = run_end;
    }
    if start < batch.len() {
        chunks.push(start..batch.len());
    }
    chunks
}

/// The end (exclusive, offset by `offset`) of each atom of `run`: a cut after position `i` is allowed when the
/// furthest last position of any site met so far is `i`.
fn atom_ends(run: &[UnresolvedReference], offset: usize) -> Vec<usize> {
    let sites: Vec<_> = run.iter().map(|r| (r.from_node_id.as_str(), r.line, r.column)).collect();
    let last: HashMap<_, _> = sites.iter().enumerate().map(|(i, site)| (site, i)).collect();
    let mut furthest = 0;
    let mut ends = Vec::new();
    for (i, site) in sites.iter().enumerate() {
        furthest = furthest.max(last[site]);
        if furthest == i {
            ends.push(offset + i + 1);
        }
    }
    ends
}

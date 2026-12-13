//! `impact_of_many`: lockstep incoming-edge walks from one set of seeds.

use super::{BlastStore, IncomingEdge, BLAST_WALK_KINDS};
use std::collections::{HashMap, HashSet};
use store::StoreError;
use tool_support::queries_shared::BlastNode;

/// One walk's state: whether it skips questionable call edges, what it has seen, found, and will expand next.
struct Walk {
    skip: bool,
    visited: HashSet<String>,
    hits: Vec<WalkHit>,
    frontier: Vec<String>,
}

/// The fork's `impactOfMany` (blast.ts:287-332): walks incoming edges in frontier batches, one `incoming_edges`
/// query per depth level and one `nodes_by_ids` query for the ids that level discovered.
///
/// Runs one walk per entry of `skip_questionable` from the same seeds, in lockstep: each level's query covers
/// the union of the walks' frontiers, so a certain walk run alongside the normal one costs no extra query. A
/// walk with `skip_questionable` true does not follow questionable call edges. The result has one hit list per
/// walk, in the same order. `max_depth` `None` is the full closure.
///
/// Seeds are pre-visited, so a seed is never its own hit and an edge between two seeds is never reported. Each
/// node is reported once per walk, at the depth it was first reached. The visited set is also what ends an
/// unbounded walk: the frontier empties once no unvisited node points into it. Within a level the frontier is
/// expanded in order, and each node's edges come in the store's (kind, source) order.
pub(crate) fn impact_of_many(
    store: &dyn BlastStore,
    seeds: &[BlastNode],
    max_depth: Option<u32>,
    skip_questionable: &[bool],
) -> Result<Vec<Vec<WalkHit>>, StoreError> {
    let mut walks: Vec<Walk> = skip_questionable
        .iter()
        .map(|&skip| Walk {
            skip,
            visited: seeds.iter().map(|s| s.id.clone()).collect(),
            hits: Vec::new(),
            frontier: seeds.iter().map(|s| s.id.clone()).collect(),
        })
        .collect();
    let mut depth = 1;
    while max_depth.is_none_or(|max| depth <= max) && walks.iter().any(|w| !w.frontier.is_empty()) {
        let targets = unique(walks.iter().flat_map(|w| &w.frontier));
        let mut by_target: HashMap<String, Vec<IncomingEdge>> = HashMap::new();
        for e in store.incoming_edges(&targets, BLAST_WALK_KINDS)? {
            by_target.entry(e.target.clone()).or_default().push(e);
        }
        let mut levels: Vec<Vec<WalkHit>> = walks
            .iter_mut()
            .map(|w| expand(w, &by_target, depth))
            .collect();
        let discovered = unique(levels.iter().flatten().map(|h| &h.id));
        if !discovered.is_empty() {
            let nodes: HashMap<String, BlastNode> = store
                .nodes_by_ids(&discovered)?
                .into_iter()
                .map(|n| (n.id.clone(), n))
                .collect();
            for h in levels.iter_mut().flatten() {
                h.node = nodes.get(&h.id).cloned();
            }
        }
        for (w, level) in walks.iter_mut().zip(levels) {
            w.hits.extend(level);
        }
        depth += 1;
    }
    Ok(walks.into_iter().map(|w| w.hits).collect())
}

/// The ids of `ids` without repeats, in first-seen order, as the fork's `[...new Set(...)]` keeps them.
fn unique<'a>(ids: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.filter(|id| seen.insert(id.as_str())).cloned().collect()
}

/// One level of `walk`: every unvisited source of an edge into its frontier, in order, becomes a hit at `depth`
/// and the next frontier.
fn expand(
    walk: &mut Walk,
    by_target: &HashMap<String, Vec<IncomingEdge>>,
    depth: u32,
) -> Vec<WalkHit> {
    let mut level = Vec::new();
    let mut next = Vec::new();
    for current in &walk.frontier {
        for edge in by_target.get(current).into_iter().flatten() {
            if (walk.skip && edge.questionable) || !walk.visited.insert(edge.source.clone()) {
                continue;
            }
            level.push(WalkHit {
                node: None,
                id: edge.source.clone(),
                relation: edge.kind.clone(),
                depth,
            });
            next.push(edge.source.clone());
        }
    }
    walk.frontier = next;
    level
}

/// A node one walk reached (the fork's `Hit`, blast.ts:262-267): its id, the node when the index holds it
/// (`None` for a dangling edge endpoint), the kind of the edge it was reached by, and the depth.
#[derive(Debug, Clone)]
pub(crate) struct WalkHit {
    pub(crate) node: Option<BlastNode>,
    pub(crate) id: String,
    pub(crate) relation: String,
    pub(crate) depth: u32,
}

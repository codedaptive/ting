//! `blast_radius`: what a diff's changed lines reach in the graph.

use blast_store_api::{BlastNode, BlastStore};
use super::changed_areas::changed_areas;
use super::group_by_module::group_by_module;
use super::impact_of_many::impact_of_many;
use tool_blast_seeds::seeds_for_file;
use super::impact_of_many::WalkHit;
use super::{BlastReport, Impacted, Seed};
use std::collections::{HashMap, HashSet};
use store::StoreError;
use tool_support::queries_shared::{ChangeStatus, ChangedFile};

/// A dependent at the shallowest depth any changed file reached it, and the files whose walk reached it.
struct Merged {
    hit: Impacted,
    from: Vec<String>,
}

/// The fork's `blastRadius` (blast.ts:344-418): the blast radius of `changed` against the index behind `store`.
/// `basis` labels the range the diff was read from; `depth` `None` walks the full closure.
///
/// A deleted file is listed in `deleted` and a file the index does not hold in `unindexed`; neither is walked.
/// Every other file's seeds (`seeds_for_file`: its owning symbols, then its file node when that is a seed) are
/// walked once per file, so a module's `from` names the changed files that actually reach it rather than every
/// file in the diff. Without `strict` each walk runs twice in lockstep: the normal walk, which follows every
/// `BLAST_WALK_KINDS` edge, and a certain walk, which skips questionable call edges. A dependent the normal walk
/// reaches but no file's certain walk reaches within the depth is marked `questionable`. With `strict` only the
/// certain walk runs, so those dependents are left out and every relation and depth comes from it. A dependent
/// several files reach keeps the shallowest depth; a dangling edge endpoint has no location and is dropped.
pub fn blast_radius(
    store: &dyn BlastStore,
    changed: Vec<ChangedFile>,
    basis: &str,
    depth: Option<u32>,
    strict: bool,
) -> Result<BlastReport, StoreError> {
    let mut seeds: Vec<Seed> = Vec::new();
    let mut unindexed = Vec::new();
    let mut deleted = Vec::new();
    let mut seed_nodes: Vec<(String, Vec<BlastNode>)> = Vec::new();
    let mut merged: Vec<Merged> = Vec::new();
    let mut merged_at: HashMap<String, usize> = HashMap::new();
    let mut certain: HashSet<String> = HashSet::new();
    let walks: &[bool] = if strict { &[true] } else { &[false, true] };

    for file in &changed {
        if file.status == ChangeStatus::Deleted {
            deleted.push(file.path.clone());
            continue;
        }
        let Some(file_node) = store.file_node(&file.path)? else {
            unindexed.push(file.path.clone());
            continue;
        };
        let selected = seeds_for_file(store, file)?;
        let mut walk_seeds = selected.symbols;
        seeds.extend(walk_seeds.iter().map(|node| Seed {
            node: node.clone(),
            whole_file: false,
        }));
        if selected.file {
            seeds.push(Seed {
                node: file_node.clone(),
                whole_file: true,
            });
            walk_seeds.push(file_node);
        }
        let mut hits = impact_of_many(store, &walk_seeds, depth, walks)?.into_iter();
        let reached = hits.next().unwrap_or_default();
        certain.extend(hits.next().unwrap_or_default().into_iter().map(|h| h.id));
        match seed_nodes.iter_mut().find(|(p, _)| *p == file.path) {
            Some((_, nodes)) => *nodes = walk_seeds,
            None => seed_nodes.push((file.path.clone(), walk_seeds)),
        }
        merge_reached(&mut merged, &mut merged_at, reached, &file.path);
    }

    let origins: HashMap<String, Vec<String>> = merged
        .iter()
        .map(|m| (m.hit.node.id.clone(), m.from.clone()))
        .collect();
    // Marked after the merge, so a certain reach from any changed file clears the mark.
    let impacted: Vec<Impacted> = merged
        .into_iter()
        .map(|m| Impacted {
            questionable: !strict && !certain.contains(&m.hit.node.id),
            ..m.hit
        })
        .collect();
    let (modules, test_modules) = group_by_module(&impacted, &changed, &origins);
    let areas = changed_areas(store, &changed, &seed_nodes, &modules)?;
    Ok(BlastReport {
        basis: basis.to_string(),
        depth,
        changed,
        unindexed,
        deleted,
        seeds,
        impacted,
        modules,
        test_modules,
        areas,
        strict,
        outside_focus: None,
    })
}

/// Merges the dependents one changed file's walk `reached` into `merged` (indexed by id in `merged_at`): a new
/// dependent is added with `path` as its origin; one already there gains `path` and keeps the shallower hit.
fn merge_reached(
    merged: &mut Vec<Merged>,
    merged_at: &mut HashMap<String, usize>,
    reached: Vec<WalkHit>,
    path: &str,
) {
    for h in reached {
        // A dangling endpoint has no location to group or open.
        let Some(node) = h.node else { continue };
        let hit = Impacted {
            node,
            relation: h.relation,
            depth: h.depth,
            questionable: false,
        };
        let Some(&at) = merged_at.get(&hit.node.id) else {
            merged_at.insert(hit.node.id.clone(), merged.len());
            merged.push(Merged {
                hit,
                from: vec![path.to_string()],
            });
            continue;
        };
        let prev = &mut merged[at];
        if !prev.from.iter().any(|f| f == path) {
            prev.from.push(path.to_string());
        }
        // Two hops from one changed file and one hop from another is one hop from this diff.
        if hit.depth < prev.hit.depth {
            prev.hit = hit;
        }
    }
}

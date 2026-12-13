//! `rank_suspects`: candidate rows grouped by target, flagged, scored and ranked (fork `findSuspectsInDb` after its
//! SQL).

use super::{
    compare_edges, compare_targets, edge_flags, CandidateRow, FactsCache, Suspect, SuspectEdge, SuspectFacts,
    SuspectFlag, SuspectOptions,
};
use std::collections::{BTreeSet, HashMap};

/// One target while rows are read: its suspect so far, the union of its edges' flags, and its kept edges with scores.
struct Group {
    suspect: Suspect,
    flags: BTreeSet<SuspectFlag>,
    scored: Vec<(u32, SuspectEdge)>,
}

/// Reads the rows once, in order. Each row updates its target's edge count, score (the max edge score) and flags (the
/// union); its edge is kept only when `max_edges_per_target` is above 0, and a target's kept list is trimmed to the
/// best `max_edges_per_target` whenever it reaches twice that, so a target's kept edges stay bounded however many rows it has.
/// The sorts are stable, so rows equal on every key keep their input order. Targets are then ranked and the limit
/// applied.
pub fn rank_suspects(
    rows: impl IntoIterator<Item = CandidateRow>,
    facts: &dyn SuspectFacts,
    options: &SuspectOptions,
) -> Vec<Suspect> {
    let keep = options.max_edges_per_target;
    let mut cache = FactsCache::new(facts);
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<Group> = Vec::new();
    for row in rows {
        let at = *index.entry(row.target_id.clone()).or_insert_with(|| {
            groups.push(new_group(&row, &mut cache));
            groups.len() - 1
        });
        let group = &mut groups[at];
        let flags = edge_flags(&row, group.suspect.definitions, &mut cache);
        let score = flags.iter().map(|flag| flag.weight()).sum();
        group.flags.extend(flags.iter().copied());
        group.suspect.score = group.suspect.score.max(score);
        group.suspect.edge_count += 1;
        if keep == 0 {
            continue;
        }
        group.scored.push((score, edge_of(row, flags)));
        if group.scored.len() >= keep.saturating_mul(2) {
            best(&mut group.scored, keep);
        }
    }
    let mut suspects: Vec<Suspect> = groups.into_iter().map(|group| finish(group, keep)).collect();
    suspects.sort_by(compare_targets);
    if let Some(limit) = options.limit {
        suspects.truncate(limit);
    }
    suspects
}

/// A target's group from its first row; its definitions count is read here, once per target.
fn new_group(row: &CandidateRow, cache: &mut FactsCache) -> Group {
    Group {
        suspect: Suspect {
            target_id: row.target_id.clone(),
            target_name: row.target_name.clone(),
            target_qualified_name: row.target_qualified_name.clone(),
            target_kind: row.target_kind.clone(),
            target_file: row.target_file.clone(),
            target_line: row.target_line,
            language: row.target_language.clone(),
            flags: Vec::new(),
            definitions: cache.definitions(&row.target_name, &row.target_language),
            score: 0,
            edge_count: 0,
            edges: Vec::new(),
        },
        flags: BTreeSet::new(),
        scored: Vec::new(),
    }
}

fn edge_of(row: CandidateRow, flags: Vec<SuspectFlag>) -> SuspectEdge {
    SuspectEdge {
        caller_id: row.caller_id,
        caller_name: row.caller_name,
        caller_file: row.caller_file,
        line: row.line,
        ref_name: row.ref_name,
        resolved_by: row.resolved_by,
        confidence: row.confidence,
        flags,
    }
}

/// Sorts the scored edges and keeps the best `keep`.
fn best(scored: &mut Vec<(u32, SuspectEdge)>, keep: usize) {
    scored.sort_by(compare_edges);
    scored.truncate(keep);
}

/// The finished suspect: flags in fork order (the set's order) and the best `keep` edges.
fn finish(mut group: Group, keep: usize) -> Suspect {
    best(&mut group.scored, keep);
    group.suspect.flags = group.flags.into_iter().collect();
    group.suspect.edges = group.scored.into_iter().map(|(_, edge)| edge).collect();
    group.suspect
}

//! `changed_areas`: the changed files grouped into directory areas, with their test signal.

use blast_store_api::{BlastNode, BlastStore};
use super::area_signal::area_signal;
use super::coarsen::{coarsen, MAX_AREAS};
use super::{dir_label, Area, Module};
use shared_text::locale_compare;
use std::collections::{BTreeSet, HashMap, HashSet};
use graph_data::GraphError;
use tool_support_edges::TEST_PATH;
use tool_support_diff::ChangedFile;

/// The fork's `changedAreas` (blast.ts:431-512): groups the changed files of `seed_nodes` (path, walk seeds; in
/// the order the files were walked) into directory areas, folded to MAX_AREAS, and works out whether each one's
/// tests moved (`area_signal`). A changed test file is the signal, not a source of blast radius, so it is in no
/// area.
///
/// Two batched store queries over the seed ids count in-degree and test-file sources per target. They count
/// every edge kind and are not filtered by `strict`: these counts serve hub ranking and the test signal, not the
/// walk, so a questionable call edge still counts there.
///
/// Areas are ordered by how many of `modules` each reaches (a module whose `from` holds one of its files), then
/// by size, then label.
pub(crate) fn changed_areas(
    store: &dyn BlastStore,
    changed: &[ChangedFile],
    seed_nodes: &[(String, Vec<BlastNode>)],
    modules: &[Module],
) -> Result<Vec<Area>, GraphError> {
    let changed_tests: HashSet<&str> = changed
        .iter()
        .map(|c| c.path.as_str())
        .filter(|p| TEST_PATH.is_match(p))
        .collect();
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for (path, _) in seed_nodes.iter().filter(|(p, _)| !TEST_PATH.is_match(p)) {
        let dir = dir_label(path);
        match groups.iter_mut().find(|(k, _)| *k == dir) {
            Some((_, paths)) => paths.push(path.clone()),
            None => groups.push((dir, vec![path.clone()])),
        }
    }
    coarsen(&mut groups, MAX_AREAS);

    let seeds_of: HashMap<&str, &[BlastNode]> = seed_nodes
        .iter()
        .map(|(p, n)| (p.as_str(), n.as_slice()))
        .collect();
    let mut seen = HashSet::new();
    let seed_ids: Vec<String> = groups
        .iter()
        .flat_map(|(_, paths)| paths)
        .flat_map(|p| seeds_of.get(p.as_str()).copied().unwrap_or_default())
        .map(|n| n.id.clone())
        .filter(|id| seen.insert(id.clone()))
        .collect();
    let in_degree = store.in_degree(&seed_ids)?;
    let test_sources: HashMap<String, BTreeSet<String>> = store
        .incoming_source_paths(&seed_ids)?
        .into_iter()
        .map(|(target, paths)| {
            (
                target,
                paths
                    .into_iter()
                    .filter(|p| TEST_PATH.is_match(p))
                    .collect(),
            )
        })
        .filter(|(_, tests): &(String, BTreeSet<String>)| !tests.is_empty())
        .collect();

    let mut areas: Vec<Area> = groups
        .into_iter()
        .map(|(dir, paths)| {
            let files: Vec<(&str, &[BlastNode])> = paths
                .iter()
                .map(|p| {
                    (
                        p.as_str(),
                        seeds_of.get(p.as_str()).copied().unwrap_or_default(),
                    )
                })
                .collect();
            area_signal(dir, &files, &in_degree, &test_sources, &changed_tests)
        })
        .collect();
    let reach = |a: &Area| {
        modules
            .iter()
            .filter(|m| m.from.iter().any(|f| a.files.contains(f)))
            .count()
    };
    areas.sort_by(|a, b| {
        reach(b)
            .cmp(&reach(a))
            .then(b.files.len().cmp(&a.files.len()))
            .then_with(|| locale_compare(&a.label, &b.label))
    });
    Ok(areas)
}

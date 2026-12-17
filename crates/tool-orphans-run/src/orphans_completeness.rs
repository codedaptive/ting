//! `orphans_completeness`: the reasons an orphans report may be missing edges (SPEC-codegraph-server rules 45-46).

use tool_orphans_model::OrphansStore;
use tool_orphans_report::{GuessEdge, OrphanEntry, OrphansReport};
use serde_json::Map;
use shared_model::{EdgeKind, Language, NodeKind};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use graph_api::{FileReads, SyncReads};
use graph_data::GraphError;
use tool_support_completeness::{dispatch_reachable, reason_details, Completeness, ReasonKind};
use tool_support_folder::{size_exceeded_not_indexed_count, stored_not_indexed_counts, NotIndexedCounts};
use tool_support_edges::is_candidate_edge;

/// The judgement of one report: `unresolved` for the failed references that are evidence for a guessed entry, each
/// counted once (`OrphansReport::unresolved_refs`), with the names of the guessed entries they name, `name-only`
/// for their guess edges bound by name only, `dynamic` for the listed symbols (both lists) in rule 46's dispatch set
/// (`dispatch_reachable`), `not-indexed` for the source files not in the index and `DataFiles` for the data files
/// and ignored paths, from `files` and `metadata`, classed with the project's custom extensions `overrides`
/// (`stored_not_indexed_counts`), plus the over-size source files of `files` under `root` (`size_exceeded_not_indexed_count`,
/// counted in `not-indexed`) and `unheld`, the paths a sparse
/// folder with no base does not hold. `stale`
/// and `incomplete-index` are added when the answer finishes, from the state it was read from and the listed files
/// that differ on disk (`Completeness::add_state` in `render_orphans_answer`); `cut-short` applies only to a read whose every try saw the
/// index change, which has no report.
pub(crate) fn orphans_completeness(
    report: &OrphansReport,
    store: &dyn OrphansStore,
    files: &dyn FileReads,
    metadata: &dyn SyncReads,
    overrides: Option<&HashMap<String, Language>>,
    root: &Path,
    sources: &dyn source_api::SourceLanguage,
    unheld: NotIndexedCounts,
) -> Result<Completeness, GraphError> {
    let mut completeness = Completeness::default();
    let unresolved = report.guessed.iter().filter(|g| g.unresolved_count > 0).map(|g| g.entry.name.as_str());
    completeness.add(reason_details(ReasonKind::Unresolved, report.unresolved_refs, &distinct(unresolved)));
    let name_only = report
        .guessed
        .iter()
        .flat_map(|g| g.edges.iter().filter(|edge| bound_by_name(edge, &g.entry.path)))
        .count();
    completeness.add(reason_details(ReasonKind::NameOnly, name_only, &[]));
    completeness.add(reason_details(ReasonKind::Dynamic, 0, &dispatch_names(report, store)?));
    let mut not_indexed = stored_not_indexed_counts(files, |key| metadata.metadata(key), overrides)? + unheld;
    not_indexed.code += size_exceeded_not_indexed_count(files, overrides, root, sources)?;
    completeness.add(reason_details(ReasonKind::NotIndexed, not_indexed.code, &[]));
    completeness.add(reason_details(ReasonKind::DataFiles, not_indexed.data, &[]));
    Ok(completeness)
}

/// Whether tool-support's candidate rule marks a guess edge into a symbol of `target_path` as bound by name only;
/// its metadata is rebuilt from the `resolvedBy` and `confidence` the edge carries.
fn bound_by_name(edge: &GuessEdge, target_path: &str) -> bool {
    let Ok(kind) = edge.kind.parse::<EdgeKind>() else {
        return false;
    };
    let mut metadata = Map::new();
    if let Some(resolved_by) = &edge.resolved_by {
        metadata.insert("resolvedBy".into(), resolved_by.clone().into());
    }
    if let Some(confidence) = edge.confidence {
        metadata.insert("confidence".into(), confidence.into());
    }
    is_candidate_edge(kind, Some(&metadata), Some(&edge.source_path), Some(target_path))
}

/// The distinct names of the listed entries, orphaned first then guessed, that dynamic dispatch can reach, judged
/// from their kind, the language, visibility and static flag `store.details` reads, and the kinds of the nodes
/// holding them. An entry with no detail or an unparsed language is read as `Language::Unknown` with neither modifier
/// known; an unparsed kind as not reachable.
fn dispatch_names<'a>(report: &'a OrphansReport, store: &dyn OrphansStore) -> Result<Vec<&'a str>, GraphError> {
    let entries: Vec<&OrphanEntry> = report.orphans.iter().chain(report.guessed.iter().map(|g| &g.entry)).collect();
    let ids: Vec<String> = entries.iter().map(|e| e.id.clone()).collect();
    let details = store.details(&ids)?;
    let owners = owner_kinds(store, &ids)?;
    let reachable = |e: &&OrphanEntry| {
        let Ok(kind) = e.kind.parse::<NodeKind>() else {
            return false;
        };
        let detail = details.get(&e.id);
        let language = detail.and_then(|d| d.language.parse().ok()).unwrap_or(Language::Unknown);
        let (visibility, is_static) = detail.map_or((None, None), |d| (d.visibility, d.is_static));
        dispatch_reachable(kind, language, visibility, is_static, || owners.get(&e.id).cloned().unwrap_or_default())
    };
    Ok(distinct(entries.into_iter().filter(reachable).map(|e| e.name.as_str())))
}

/// Per id in `ids`, the kinds of the nodes holding it by a `contains` edge, in two batched reads; a holder with no
/// node or an unparsed kind is left out.
/// Not shared with tool-support's `owner_kinds` in `nodes_completeness`: that one reads one node's owners through the
/// graph, only when `dispatch_reachable` asks, keeping a failed read in the graph's error slot; this one batches every
/// listed entry in two reads through this crate's own `OrphansStore` and returns the error.
fn owner_kinds(store: &dyn OrphansStore, ids: &[String]) -> Result<HashMap<String, Vec<NodeKind>>, GraphError> {
    let parents = store.parents(ids)?;
    let parent_ids: Vec<String> = parents.values().flatten().cloned().collect::<BTreeSet<_>>().into_iter().collect();
    let kinds: HashMap<String, NodeKind> =
        store.nodes_by_ids(&parent_ids)?.into_iter().filter_map(|n| Some((n.id, n.kind.parse().ok()?))).collect();
    Ok(parents
        .into_iter()
        .map(|(child, holders)| (child, holders.iter().filter_map(|h| kinds.get(h).copied()).collect()))
        .collect())
}

/// `names` without repeats, in first-seen order.
fn distinct<'a>(names: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let mut out = Vec::new();
    for name in names {
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

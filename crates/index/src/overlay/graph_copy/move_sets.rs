use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::super::move_below::SourcedEdge;
use super::config_files::config_files;
use super::config_languages::config_languages;
use super::definition_changes::definition_changes;
use super::graph_move::GraphMove;
use super::move_views::MoveViews;
use super::reference_names::reference_names;
use super::sourced_edges::sourced_edges;
use ::resolve::{definition_delta, definition_reach, DefinitionReach};
use ::resolve_base::import_path::is_esm_language;
use ::resolve_base::store_context::StoreContext;
use ::shared::{Language, Node};
use ::store::{EdgeReads, OverlayBase, ReferenceKey, Store, StoreError};

pub(super) struct MoveSets {
    pub delta_below: BTreeSet<String>,
    pub reach: DefinitionReach,
    pub layer_delta_before: BTreeSet<String>,
    pub layer_delta_after: BTreeSet<String>,
    pub layer_view_changed_definition_names: BTreeSet<String>,
    pub moved_reference_names: BTreeSet<String>,
    pub layer_reference_names: BTreeSet<String>,
    pub reference_languages: BTreeSet<Language>,
    pub config_definition_names: BTreeSet<String>,
    pub config_parked: HashSet<ReferenceKey>,
    pub config_languages_moved: BTreeSet<Language>,
    pub layer_view_changed_config_languages: BTreeSet<Language>,
    pub config_languages_before: BTreeSet<Language>,
    pub config_languages_after: BTreeSet<Language>,
    pub config_files_before: BTreeSet<String>,
    pub config_files_after: BTreeSet<String>,
}

impl MoveSets {
    pub(super) fn read(
        copy: &Store,
        graph_move: &GraphMove<'_>,
        views: &MoveViews,
        held_edges: &[SourcedEdge],
    ) -> Result<Self, StoreError> {
        let delta = |from: &BTreeMap<String, Vec<Node>>, to: &BTreeMap<String, Vec<Node>>| {
            definition_delta(&definition_changes(&views.moved, &MoveViews::view(from), &MoveViews::view(to)))
        };
        let below = definition_changes(&views.moved, &MoveViews::view(&views.then), &MoveViews::view(&views.now));
        let configs = config_files(&views.moved);
        let config_files_before: BTreeSet<String> =
            configs.iter().filter(|path| views.held.contains_key(*path)).cloned().collect();
        let config_files_after: BTreeSet<String> =
            configs.iter().filter(|path| views.holds_after(graph_move, path)).cloned().collect();
        let config_changed: BTreeSet<String> = configs
            .iter()
            .filter(|path| {
                let before = views.held.get(*path).cloned().unwrap_or_else(|| graph_move.blobs_then.get(*path).cloned());
                before.as_ref() != graph_move.blobs_own.get(*path)
            })
            .cloned()
            .collect();
        let mut reference_languages: BTreeSet<_> = held_edges.iter().map(|row| row.language).collect();
        let inherited = configs.difference(&config_files_before)
            .filter(|path| !config_files_after.contains(*path)).cloned().collect();
        let config_definition_names = inherited_config_names(views, &inherited);
        let mut config_parked = HashSet::new();
        if !config_definition_names.is_empty() {
            let names: Vec<_> = config_definition_names.iter().map(String::as_str).collect();
            for (reference, node) in graph_move.below_now.failed_references_named(&names)? {
                if is_esm_language(node.language) && !views.holds_after(graph_move, &node.file_path) {
                    reference_languages.insert(node.language);
                    config_parked.insert(ReferenceKey::from(&reference));
                }
            }
        }
        let moved_out = moved_out_edges(graph_move.below_then, &views.moved, &views.then)?
            .into_iter()
            .chain(moved_out_edges(graph_move.below_now, &views.moved, &views.now)?)
            .collect::<Vec<_>>();
        Ok(Self {
            delta_below: definition_delta(&below),
            reach: definition_reach(&StoreContext::new(copy, graph_move.tree), &below),
            layer_delta_before: delta(&views.then, &views.before),
            layer_delta_after: delta(&views.now, &views.after),
            layer_view_changed_definition_names: delta(&views.before, &views.after),
            moved_reference_names: reference_names(&moved_out),
            layer_reference_names: reference_names(held_edges),
            reference_languages,
            config_definition_names,
            config_parked,
            config_languages_moved: config_languages(&configs),
            layer_view_changed_config_languages: config_languages(&config_changed),
            config_languages_before: config_languages(&config_files_before),
            config_languages_after: config_languages(&config_files_after),
            config_files_before,
            config_files_after,
        })
    }
}

fn inherited_config_names(views: &MoveViews, inherited: &BTreeSet<String>) -> BTreeSet<String> {
    if !config_languages(inherited).into_iter().any(is_esm_language) {
        return BTreeSet::new();
    }
    let paths = views.held.keys().filter(|path| !views.moved.contains(*path)).cloned().collect();
    let mut changes = definition_changes(&paths, &MoveViews::view(&views.now), &MoveViews::view(&views.after));
    changes.retain(|change| change.before.iter().chain(&change.after).any(|node| is_esm_language(node.language)));
    definition_delta(&changes)
}

fn moved_out_edges(
    reader: &dyn OverlayBase,
    moved: &BTreeSet<String>,
    nodes: &BTreeMap<String, Vec<Node>>,
) -> Result<Vec<SourcedEdge>, StoreError> {
    let ids: Vec<&str> =
        moved.iter().filter_map(|path| nodes.get(path)).flatten().map(|node| node.id.as_str()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let edges = EdgeReads::edges_out_of(reader, &ids, &[])?;
    sourced_edges(reader, edges)
}

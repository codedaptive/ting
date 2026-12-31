use std::collections::HashSet;
use std::sync::atomic::AtomicBool;

use super::super::move_below::{catch_up_over_move, must_build_again, MoveInputs, MoveOutcome, SourcedEdge};
use super::edge_then::edge_then;
use super::graph_catch_up::GraphCatchUp;
use super::graph_move::GraphMove;
use super::held_edges::held_edges;
use super::move_sets::MoveSets;
use super::move_views::MoveViews;
use super::moved_between::moved_between;
use super::resolve_pending::resolve_pending;
use super::sourced_edges::sourced_edges;
use super::write_graph_move::write_graph_move;
use super::write_moved_rows::write_moved_rows;
use crate::{now_ms, IndexOptions};
use ::store::layer_file::LayerFileWrites;
use ::shared::Node;
use ::store::{EdgeKey, EdgeReads, NodeReads, Store, StoreError};

pub fn catch_up_graph_copy(
    copy: &Store,
    graph_move: &GraphMove<'_>,
    options: &IndexOptions,
    cancel: Option<&AtomicBool>,
) -> Result<GraphCatchUp, StoreError> {
    let moved = moved_between(graph_move.blobs_then, graph_move.blobs_now);
    let digest_then = graph_move.chain_then.first().map(|below| below.scope_digest.as_str());
    let Some(parent_now) = graph_move.chain_now.first() else {
        return Ok(GraphCatchUp::BuildAgain);
    };
    if must_build_again(Some(&moved), digest_then, &parent_now.scope_digest) {
        return Ok(GraphCatchUp::BuildAgain);
    }
    let stamp = options.indexed_at.unwrap_or_else(now_ms);
    LayerFileWrites::replace_layers_below(copy, graph_move.chain_then)?;
    copy.begin_index_job(stamp)?;
    let mut views = MoveViews::read(copy, graph_move, moved)?;
    let mut held = held_edges(copy, graph_move.below_then, &views)?;
    if !write_moved_rows(copy, graph_move.tree, graph_move.in_scope, views.rows_to_write(graph_move), options, cancel)? {
        return Ok(GraphCatchUp::Stopped);
    }
    views.read_after(copy, graph_move)?;
    let vanished = take_vanished_replacements(&views, &mut held);
    let sets = MoveSets::read(copy, graph_move, &views, &held)?;
    let own_blob = |path: &str| graph_move.blobs_own.get(path).cloned();
    let below_blob = |path: &str| graph_move.blobs_now.get(path).cloned();
    let node_file = |id: &str| {
        let first = |nodes: Result<Vec<Node>, StoreError>| nodes.ok()?.into_iter().next();
        first(NodeReads::nodes_by_ids(copy, &[id]))
            .or_else(|| first(NodeReads::nodes_by_ids(graph_move.below_then, &[id])))
            .map(|node| node.file_path)
    };
    let hidden_edge_then = |key: &EdgeKey| edge_then(graph_move.below_then, graph_move.tree, key);
    let edges_below_now_into = |ids: &[String]| {
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        sourced_edges(graph_move.below_now, EdgeReads::edges_into(graph_move.below_now, &ids, &[])?)
    };
    let inputs = MoveInputs {
        below_now: graph_move.chain_now,
        moved: Some(&views.moved),
        own_blob: &own_blob,
        below_blob: &below_blob,
        nodes_below_then: &MoveViews::view(&views.then),
        nodes_below_now: &MoveViews::view(&views.now),
        layer_nodes_before: &MoveViews::view(&views.before),
        layer_nodes_after: &MoveViews::view(&views.after),
        node_file: &node_file,
        begin: &|| {
            if !vanished.is_empty() {
                LayerFileWrites::drop_own_edges(copy, &vanished)?;
            }
            Ok(())
        },
        held_edges: &held,
        hidden_edge_then: &hidden_edge_then,
        edges_below_now_into: &edges_below_now_into,
        delta_below: &sets.delta_below,
        reach: &sets.reach,
        layer_delta_before: &sets.layer_delta_before,
        layer_delta_after: &sets.layer_delta_after,
        layer_view_changed_definition_names: &sets.layer_view_changed_definition_names,
        moved_parked_keys: sets.reach.parked_keys.clone(),
        moved_reference_names: &sets.moved_reference_names,
        layer_reference_names: &sets.layer_reference_names,
        reference_languages: &sets.reference_languages,
        config_languages_moved: &sets.config_languages_moved,
        layer_view_changed_config_languages: &sets.layer_view_changed_config_languages,
        config_languages_before: &sets.config_languages_before,
        config_languages_after: &sets.config_languages_after,
        config_files_before: &sets.config_files_before,
        config_files_after: &sets.config_files_after,
    };
    match catch_up_over_move(copy, copy, &inputs)? {
        MoveOutcome::BuildAgain => return Ok(GraphCatchUp::BuildAgain),
        MoveOutcome::Reached(work) => {
            write_graph_move(copy, &work, &sets, graph_move.below_then, &held, stamp)?;
        }
        MoveOutcome::Current | MoveOutcome::Recorded => {}
    }
    if !resolve_pending(copy, graph_move.tree, options, cancel)? {
        return Ok(GraphCatchUp::Stopped);
    }
    Ok(GraphCatchUp::Caught)
}

fn take_vanished_replacements(views: &MoveViews, held: &mut Vec<SourcedEdge>) -> Vec<EdgeKey> {
    let live: HashSet<_> = views.moved.iter()
        .filter(|path| !views.held.contains_key(*path))
        .filter_map(|path| views.after.get(path))
        .flatten()
        .map(|node| node.id.as_str())
        .collect();
    let mut vanished = Vec::new();
    held.retain(|row| {
        if views.held.contains_key(&row.file) || !views.moved.contains(&row.file) || live.contains(row.edge.source.as_str()) {
            return true;
        }
        vanished.push(EdgeKey::from(&row.edge));
        false
    });
    vanished
}

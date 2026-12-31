use std::collections::{BTreeMap, BTreeSet};

use super::graph_move::GraphMove;
use super::nodes_by_path::nodes_by_path;
use ::shared::Node;
use ::store::layer_file::LayerFileReads;
use ::store::{Store, StoreError};

pub(super) struct MoveViews {
    pub moved: BTreeSet<String>,
    pub held: BTreeMap<String, Option<String>>,
    pub then: BTreeMap<String, Vec<Node>>,
    pub now: BTreeMap<String, Vec<Node>>,
    pub before: BTreeMap<String, Vec<Node>>,
    pub after: BTreeMap<String, Vec<Node>>,
}

impl MoveViews {
    pub(super) fn read(copy: &Store, graph_move: &GraphMove<'_>, moved: BTreeSet<String>) -> Result<Self, StoreError> {
        let mut held: BTreeMap<String, Option<String>> =
            LayerFileReads::held_paths(copy)?.into_iter().map(|entry| (entry.path, entry.blob_id)).collect();
        for path in LayerFileReads::tombstones(copy)? {
            held.insert(path, None);
        }
        let paths: BTreeSet<String> = moved.iter().chain(held.keys()).cloned().collect();
        let then = nodes_by_path(graph_move.below_then, &paths)?;
        let now = nodes_by_path(graph_move.below_now, &paths)?;
        let mut before = nodes_by_path(copy, &paths)?;
        for (path, nodes) in &then {
            if !held.contains_key(path) {
                before.insert(path.clone(), nodes.clone());
            }
        }
        Ok(Self { moved, held, then, now, before, after: BTreeMap::new() })
    }

    pub(super) fn holds_after(&self, graph_move: &GraphMove<'_>, path: &str) -> bool {
        graph_move.blobs_own.get(path) != graph_move.blobs_now.get(path)
    }

    pub(super) fn rows_to_write(&self, graph_move: &GraphMove<'_>) -> Vec<String> {
        self.moved
            .iter()
            .filter(|path| self.holds_after(graph_move, path))
            .filter(|path| self.held.get(*path).cloned() != Some(graph_move.blobs_own.get(*path).cloned()))
            .cloned()
            .collect()
    }

    pub(super) fn read_after(&mut self, copy: &Store, graph_move: &GraphMove<'_>) -> Result<(), StoreError> {
        let mut after = nodes_by_path(copy, &self.then.keys().cloned().collect())?;
        for path in &self.moved {
            if !self.holds_after(graph_move, path) {
                after.insert(path.clone(), self.now.get(path).cloned().unwrap_or_default());
            } else if !graph_move.blobs_own.contains_key(path) {
                after.insert(path.clone(), Vec::new());
            }
        }
        self.after = after;
        Ok(())
    }

    pub(super) fn view<'a>(map: &'a BTreeMap<String, Vec<Node>>) -> impl Fn(&str) -> Vec<Node> + 'a {
        move |path| map.get(path).cloned().unwrap_or_default()
    }
}

//! `BatchOp`: one call a sync batch holds until `commit`.

use super::search_writer::SearchWriter;
use ::shared_model::Node;
use search_sidecar::read_search_meta;
use std::collections::HashMap;

/// A `replace_file` or `remove_file` call of the open batch, kept in call order and replayed by `commit`
/// (`replay_batch`) inside the sidecar's transaction.
pub(super) enum BatchOp {
    /// The file at `path` now holds exactly `nodes` (one node per id, `unique_nodes`).
    Replace { path: String, nodes: Vec<Node> },
    /// The file at `path` is no longer indexed.
    Remove { path: String },
}

impl SearchWriter {
    /// Start a sync batch: read the sidecar's meta, which the batch's totals start from and `commit` checks is still
    /// there. Neither file is locked until `commit`, which opens both transactions. A batch still open from an
    /// earlier `begin` is dropped first.
    pub fn begin(&mut self) -> Result<(), String> {
        self.abort_batch();
        let handles = self.handles()?;
        let meta = read_search_meta(handles.rows.as_ref())?.unwrap_or_default();
        self.batch = Some(meta);
        self.begin_meta = Some(meta);
        self.pending.clear();
        Ok(())
    }

    /// Drop the open batch, if any: its held calls are discarded and nothing of it is kept. Neither file has a
    /// transaction open between `begin` and `commit`, so there is nothing to roll back.
    pub(super) fn abort_batch(&mut self) {
        self.batch = None;
        self.begin_meta = None;
        self.pending.clear();
    }

    /// Inside a batch: the file at `path` is no longer indexed. The call is held and `commit` replays it
    /// (`replay_batch`), retiring the file's live nodes (`retire_docs`); a failure there surfaces at `commit`.
    pub fn remove_file(&mut self, path: &str) -> Result<(), String> {
        if self.batch.is_none() {
            return Err("search sidecar: remove_file outside begin/commit".to_string());
        }
        self.pending.push(BatchOp::Remove {
            path: path.to_string(),
        });
        Ok(())
    }

    /// Inside a batch: the file at `path` now holds exactly `nodes`. The call is held, one node per id
    /// (`unique_nodes`), and `commit` replays it (`replay_batch`): the file's earlier live nodes, and any live node
    /// with one of these ids, are retired; each node is posted in the delta tier under `graph_data::node_search_tokens`,
    /// recorded in `search_docs` under `path`, and counted in the live corpus totals. Nothing is written here, so a
    /// failure in that work surfaces at `commit`.
    pub fn replace_file(&mut self, path: &str, nodes: &[::shared_model::Node]) -> Result<(), String> {
        if self.batch.is_none() {
            return Err("search sidecar: replace_file outside begin/commit".to_string());
        }
        let nodes = unique_nodes(nodes).into_iter().cloned().collect();
        self.pending.push(BatchOp::Replace {
            path: path.to_string(),
            nodes,
        });
        Ok(())
    }
}

/// `nodes` with each id once, the last node given for an id in place of the earlier ones (a later node replaces an
/// earlier one, as a write to the store does), in the order of each id's first appearance.
pub(super) fn unique_nodes(nodes: &[Node]) -> Vec<&Node> {
    let mut slot: HashMap<&str, usize> = HashMap::with_capacity(nodes.len());
    let mut unique: Vec<&Node> = Vec::with_capacity(nodes.len());
    for node in nodes {
        match slot.get(node.id.as_str()) {
            Some(&at) => unique[at] = node,
            None => {
                slot.insert(node.id.as_str(), unique.len());
                unique.push(node);
            }
        }
    }
    unique
}

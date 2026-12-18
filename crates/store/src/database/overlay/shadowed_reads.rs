//! `ShadowedReads`: what an overlay hides in its base.

use std::collections::{BTreeSet, HashMap, HashSet};

use ::shared::Node;

use crate::database::keys::{EdgeKey, ReferenceKey};

/// The base rows one overlay hides, so a merged read can drop them from the base's answer. A single index's file
/// delete removes the file's nodes, every edge from or to them, the references from them and the file's BM25 counts
/// (`delete_rows_of_file`); a content-shadowed path hides the same in the base. A single index's node write replaces
/// the row of a stored id (`insert_nodes`) and keeps its edges and references, so an overlay node whose id the base
/// shows at a path the overlay does not content-shadow hides that base node row alone. Every path in `paths` hides
/// the base's file record (the overlay's record or tombstone answers for it); a path in `paths` and not in
/// `stat_paths` hides the base's content there too. Its parts:
/// - `paths`: the overlay's files and tombstones (`shadowed_paths`);
/// - `stat_paths`: the paths of `paths` whose overlay record is a stat record (`stat_paths`): the base's nodes, edges
///   and references there stay visible;
/// - `nodes`: the base's nodes at the content-shadowed paths (`paths` less `stat_paths`), as the base answers them;
/// - `edge_overrides`: the base edge keys the overlay's `edge_overrides` hide;
/// - `reference_overrides`: the base reference keys the overlay's `reference_overrides` hide;
/// - `in_place`: the overlay's copies of overridden base rows, each mapped to the id of the base row it was copied
///   from and answers in place of (`in_place_references`, by the copy's recorded ordinal).
///
/// An overlay is a few files, so the set is small. Made by `LayeredStore::unpinned_shadow`, read through
/// `LayeredStore::shadowed_reads`; its methods are one file each beside it (`shadowed_reads_*.rs`).
pub(in crate::database) struct ShadowedReads {
    pub(super) paths: BTreeSet<String>,
    pub(super) stat_paths: BTreeSet<String>,
    pub(super) nodes: Vec<Node>,
    pub(super) node_ids: HashSet<String>,
    pub(super) replaced: Vec<Node>,
    pub(super) replaced_ids: HashSet<String>,
    pub(super) edge_overrides: HashSet<EdgeKey>,
    pub(super) reference_overrides: HashSet<ReferenceKey>,
    pub(super) in_place: HashMap<i64, i64>,
}

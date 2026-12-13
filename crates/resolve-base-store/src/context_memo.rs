//! `ContextMemo`: a `StoreContext`'s remembered answers, one LRU per read.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use resolve_base_cache::lru_memo::LruMemo;
use ::shared_model::Node;
use super::MemoBounds;

/// The answers a `StoreContext` remembers for one resolution run, each memo bounded by its `MemoBounds` entry.
///
/// Why they stay right: during a run the store driver writes edges, deletes resolved reference rows and parks the
/// failed ones; it writes no node and no file record, and a run does not write the project's files. So every memo
/// but the two supertype ones holds for the whole run (the lines memo is split from the file text), and so do the
/// known-names set, since no node is added or renamed, and the stem grouping, since no file record is written. The
/// supertype answers read `extends`/`implements` edges and reference rows, which a batch's writes change: the driver
/// calls `StoreContext::forget_supertypes` with the nodes whose rows it wrote or deleted, before the next batch reads.
#[derive(Debug)]
pub(super) struct ContextMemo {
    /// Each name's nodes as one shared slice, so a hit hands out the `Arc` instead of copying the nodes.
    pub(super) nodes_by_name: LruMemo<Arc<[Node]>>,
    /// Each lowered name's nodes as one shared slice, bounded by `MemoBounds::nodes_by_name` as `nodes_by_name` is.
    pub(super) nodes_by_lower_name: LruMemo<Arc<[Node]>>,
    /// Each file's nodes as one shared slice, as `nodes_by_name` is.
    pub(super) nodes_in_file: LruMemo<Arc<[Node]>>,
    pub(super) nodes_by_qualified_name: LruMemo<Vec<Node>>,
    pub(super) node_by_id: LruMemo<Option<Node>>,
    pub(super) file_text: LruMemo<Option<String>>,
    /// Each file's lines, bounded by `MemoBounds::file_text` as the text is.
    pub(super) file_lines: LruMemo<Option<Arc<[String]>>>,
    pub(super) file_exists: LruMemo<bool>,
    pub(super) is_directory: LruMemo<bool>,
    pub(super) list_directories: LruMemo<Vec<String>>,
    pub(super) supertype_nodes: LruMemo<Vec<Node>>,
    pub(super) supertype_names: LruMemo<Vec<String>>,
    /// Whether the indexed files are remembered once read (`MemoBounds::all_files`).
    pub(super) keep_files: bool,
    /// The indexed files, sorted, and the same paths as a set, once read.
    pub(super) files: Option<(Vec<String>, HashSet<String>)>,
    /// The indexed files grouped by lowered stem (`stem_index`), built once from the indexed files when `keep_files`;
    /// it holds for the run because a run writes no file records.
    pub(super) file_stems: Option<HashMap<String, Vec<String>>>,
    /// Whether the known-names set is kept once read (`MemoBounds::nodes_by_name` above 0).
    pub(super) keep_names: bool,
    /// Every distinct node name, once read, so a name no node has answers `get_nodes_by_name` without a store read.
    pub(super) names: Option<HashSet<String>>,
}

impl ContextMemo {
    /// Empty memos sized by `bounds`.
    pub(super) fn new(bounds: &MemoBounds) -> Self {
        ContextMemo {
            nodes_by_name: LruMemo::new(bounds.nodes_by_name),
            nodes_by_lower_name: LruMemo::new(bounds.nodes_by_name),
            nodes_in_file: LruMemo::new(bounds.nodes_in_file),
            nodes_by_qualified_name: LruMemo::new(bounds.nodes_by_qualified_name),
            node_by_id: LruMemo::new(bounds.node_by_id),
            file_text: LruMemo::new(bounds.file_text),
            file_lines: LruMemo::new(bounds.file_text),
            file_exists: LruMemo::new(bounds.disk_probes),
            is_directory: LruMemo::new(bounds.disk_probes),
            list_directories: LruMemo::new(bounds.disk_probes),
            supertype_nodes: LruMemo::new(bounds.supertypes),
            supertype_names: LruMemo::new(bounds.supertypes),
            keep_files: bounds.all_files,
            files: None,
            file_stems: None,
            keep_names: bounds.nodes_by_name > 0,
            names: None,
        }
    }
}

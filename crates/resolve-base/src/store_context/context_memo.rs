use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::lru_memo::LruMemo;
use ::shared::{DirState, Node};

#[derive(Debug)]
pub(super) struct ContextMemo {
    pub(super) nodes_by_name: LruMemo<Arc<[Node]>>,
    pub(super) nodes_by_lower_name: LruMemo<Arc<[Node]>>,
    pub(super) nodes_in_file: LruMemo<Arc<[Node]>>,
    pub(super) nodes_by_qualified_name: LruMemo<Vec<Node>>,
    pub(super) node_by_id: LruMemo<Option<Node>>,
    pub(super) file_text: LruMemo<Option<String>>,
    pub(super) file_lines: LruMemo<Option<Arc<[String]>>>,
    pub(super) file_exists: LruMemo<bool>,
    pub(super) is_directory: LruMemo<Option<DirState>>,
    pub(super) list_directories: LruMemo<Vec<String>>,
    pub(super) supertype_nodes: LruMemo<Vec<Node>>,
    pub(super) supertype_names: LruMemo<Vec<String>>,
    pub(super) keep_files: bool,
    pub(super) files: Option<(Vec<String>, HashSet<String>)>,
    pub(super) file_stems: Option<HashMap<String, Vec<String>>>,
    pub(super) keep_names: bool,
    pub(super) name_misses: usize,
    pub(super) names: Option<HashSet<String>>,
}

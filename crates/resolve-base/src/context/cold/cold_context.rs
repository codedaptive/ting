use super::{
    cold_file_index::ColdFileIndex, cold_node_index::ColdNodeIndex, sharded_cache::ShardedCache,
};
use ::shared::{DirState, Edge, FileSource};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, RwLock};

pub struct ColdContext {
    pub(super) root: PathBuf,
    pub(super) source: Arc<dyn FileSource>,
    pub(super) files: ColdFileIndex,
    pub(super) nodes: ColdNodeIndex,
    pub(super) file_text: ShardedCache<Option<Arc<str>>>,
    pub(super) file_lines: ShardedCache<Option<Arc<[String]>>>,
    pub(super) file_exists_cache: ShardedCache<bool>,
    pub(super) is_directory_cache: ShardedCache<DirState>,
    pub(super) list_directories_cache: ShardedCache<Vec<String>>,
    pub(super) import_sources: HashMap<String, Vec<String>>,
    pub(super) failed_import_files: HashMap<String, Vec<String>>,
    pub(super) supertype_edges: RwLock<HashMap<String, Vec<Edge>>>,
    pub(super) unresolved_supertype_refs: RwLock<HashMap<String, Vec<(i64, String)>>>,
    pub(super) supertype_generation: AtomicU64,
}

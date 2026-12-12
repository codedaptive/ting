use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::store::Store;

use super::index_stat::IndexStat;

pub struct IndexedProject {
    pub(super) root: PathBuf,
    pub(super) db_path: PathBuf,
    pub(super) search_path: PathBuf,
    pub(super) graph: StoreGraph,
    pub(super) base: Option<Store>,
    pub(super) layer_ids: Mutex<Option<(u64, Arc<Vec<String>>)>>,
    pub(super) search: Mutex<Vec<SearchReader>>,
    pub(super) catalog: Mutex<Arc<NodeCatalog>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) read_probe: std::sync::OnceLock<Arc<dyn Fn(&Store) + Send + Sync>>,
    pub(super) search_options: SearchOptions,
    pub(super) opened_stat: IndexStat,
}

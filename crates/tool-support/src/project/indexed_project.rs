use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::shared::FileSource;
use ::store::OverlayBase;
#[cfg(any(test, feature = "test-support"))]
use ::store::Store;

use super::index_stat::IndexStat;
use super::layer_view::LayerView;
use super::shared_search_pool::SearchPool;

pub struct IndexedProject {
    pub(super) root: PathBuf,
    pub(super) db_path: PathBuf,
    pub(super) search_path: PathBuf,
    pub(super) graph: StoreGraph,
    pub(super) files: Arc<dyn FileSource>,
    pub(super) base: Option<Arc<dyn OverlayBase>>,
    pub(super) layer_ids: Mutex<Option<([u64; 2], LayerView)>>,
    pub(super) search: SearchPool,
    pub(super) catalog: Mutex<Arc<NodeCatalog>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) read_probe: std::sync::OnceLock<Arc<dyn Fn(&Store) + Send + Sync>>,
    pub(super) search_options: SearchOptions,
    pub(super) opened_stat: IndexStat,
}

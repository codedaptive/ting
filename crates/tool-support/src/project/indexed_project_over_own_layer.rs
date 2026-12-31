use std::path::Path;
use std::sync::{Arc, Mutex};

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;
use ::shared::git::canonical_path;
use ::shared::FileSource;
use ::store::{LayeredStore, OverlayBase};

use super::indexed_project::IndexedProject;
use super::shared_search_pool::shared_search_pool;
use super::stat_index::stat_index;

impl IndexedProject {
    pub fn over_own_layer(
        root: &Path,
        own: LayeredStore,
        root_graph: Box<dyn OverlayBase>,
        root_graph_file: &Path,
        files: Arc<dyn FileSource>,
    ) -> IndexedProject {
        let root = canonical_path(root);
        let base: Arc<dyn OverlayBase> = Arc::from(root_graph);
        let search_path = root_graph_file.to_path_buf();
        let store = own.into_store();
        let db_path = store.path().to_path_buf();
        let opened_stat = stat_index(&db_path);
        let graph = StoreGraph::from_stores(Arc::new(store), Vec::new());
        let search_options = SearchOptions {
            project_name_tokens: Some(derive_project_name_tokens(&root)),
            ..SearchOptions::default()
        };
        IndexedProject {
            root,
            search: shared_search_pool(&search_path),
            search_path,
            db_path,
            graph,
            files,
            base: Some(base),
            layer_ids: Mutex::new(None),
            catalog: Mutex::new(Arc::new(NodeCatalog::default())),
            #[cfg(any(test, feature = "test-support"))]
            read_probe: std::sync::OnceLock::new(),
            search_options,
            opened_stat,
        }
    }
}

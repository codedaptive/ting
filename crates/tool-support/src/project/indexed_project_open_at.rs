use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;
use ::store::location::search_index_file_path;
use ::store::{Store, STORE_READERS};

use super::database_open_error::database_open_error;
use super::indexed_project::IndexedProject;
use super::shared_search_pool::shared_search_pool;
use super::stat_index::stat_index;

impl IndexedProject {
    pub(super) fn open_at(root: PathBuf, db_path: PathBuf) -> Result<IndexedProject, String> {
        let opened_stat = stat_index(&db_path);
        let open = || {
            Store::open_reader(&db_path)
                .map(Arc::new)
                .map_err(|err| database_open_error(&db_path, err))
        };
        let first = open()?;
        let rest = (1..STORE_READERS).map(|_| open()).collect::<Result<_, _>>()?;
        let graph = StoreGraph::from_stores(first, rest);
        let search_options = SearchOptions {
            project_name_tokens: Some(derive_project_name_tokens(&root)),
            ..SearchOptions::default()
        };
        let search_path = search_index_file_path(&db_path);
        Ok(IndexedProject {
            root,
            search: shared_search_pool(&search_path),
            search_path,
            db_path,
            graph,
            base: None,
            layer_ids: Mutex::new(None),
            catalog: Mutex::new(Arc::new(NodeCatalog::default())),
            #[cfg(any(test, feature = "test-support"))]
            read_probe: std::sync::OnceLock::new(),
            search_options,
            opened_stat,
        })
    }
}

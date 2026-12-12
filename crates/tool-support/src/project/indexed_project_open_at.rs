use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;

use super::database_open_error::database_open_error;
use super::indexed_project::IndexedProject;
use super::stat_index::stat_index;

impl IndexedProject {
    pub(super) fn open_at(root: PathBuf, db_path: PathBuf) -> Result<IndexedProject, String> {
        let opened_stat = stat_index(&db_path);
        let graph =
            StoreGraph::open(&db_path).map_err(|err| database_open_error(&db_path, err))?;
        let search = SearchReader::open_current(&db_path, graph.store())
            .ok()
            .flatten();
        let search_options = SearchOptions {
            project_name_tokens: Some(derive_project_name_tokens(&root)),
            ..SearchOptions::default()
        };
        Ok(IndexedProject {
            root,
            search_path: db_path.clone(),
            db_path,
            graph,
            base: None,
            layer_ids: Mutex::new(None),
            search: Mutex::new(search.into_iter().collect()),
            catalog: Mutex::new(Arc::new(NodeCatalog::default())),
            #[cfg(any(test, feature = "test-support"))]
            read_probe: std::sync::OnceLock::new(),
            search_options,
            opened_stat,
        })
    }
}

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;
use ::shared::git::canonical_path;
use ::store::location::search_index_file_path;
use ::store::{open_shared_base_reader, open_shared_layer_reader, LayeredStore, STORE_READERS};

use super::database_open_error::database_open_error;
use super::indexed_project::IndexedProject;
use super::shared_search_pool::shared_search_pool;
use super::stat_index::stat_index;

impl IndexedProject {
    pub(super) fn open_overlay_at(
        overlay_root: &Path,
        bases: &[PathBuf],
        db_of: &dyn Fn(&Path) -> PathBuf,
    ) -> Result<IndexedProject, String> {
        let root = canonical_path(overlay_root);
        let db_path = db_of(&root);
        let Some((bottom, upper)) = bases.split_last() else {
            return IndexedProject::open_at(root, db_path);
        };
        let base_db = db_of(&canonical_path(bottom));
        let search_path = search_index_file_path(&base_db);
        let opened_stat = stat_index(&db_path);
        let base = open_shared_base_reader(&base_db)
            .map_err(|err| database_open_error(&base_db, err))?;
        let mut stack = Arc::clone(&base);
        for base_root in upper.iter().rev() {
            let path = db_of(&canonical_path(base_root));
            stack = open_shared_layer_reader(&path, stack)
                .map_err(|err| database_open_error(&path, err))?;
        }
        let open = || {
            LayeredStore::open_reader(&db_path, Arc::clone(&stack))
                .map(LayeredStore::into_store)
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
        Ok(IndexedProject {
            root,
            db_path,
            search: shared_search_pool(&search_path),
            search_path,
            graph,
            base: Some(base),
            layer_ids: Mutex::new(None),
            catalog: Mutex::new(Arc::new(NodeCatalog::default())),
            #[cfg(any(test, feature = "test-support"))]
            read_probe: std::sync::OnceLock::new(),
            search_options,
            opened_stat,
        })
    }
}

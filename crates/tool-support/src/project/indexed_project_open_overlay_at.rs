use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ::graph::graph::store_reader::StoreGraph;
use ::search::search::corpus::SearchReader;
use ::search::search::rank::NodeCatalog;
use ::search::search::rank::SearchOptions;
use ::search::search::scoring::derive_project_name_tokens;
use ::shared::git::canonical_path;
use ::store::{LayeredStore, OverlayBase, Store};

use super::database_open_error::database_open_error;
use super::indexed_project::IndexedProject;
use super::stat_index::stat_index;
use super::store_readers::STORE_READERS;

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
        let search_path = db_of(&canonical_path(bottom));
        let opened_stat = stat_index(&db_path);
        let open = || {
            let below = open_base_stack(&search_path, upper, db_of)?;
            LayeredStore::open_reader(&db_path, below)
                .map(LayeredStore::into_store)
                .map_err(|err| database_open_error(&db_path, err))
        };
        let first = open()?;
        let rest = (1..STORE_READERS).map(|_| open()).collect::<Result<_, _>>()?;
        let graph = StoreGraph::from_stores(first, rest);
        let base = Store::open_reader(&search_path)
            .map_err(|err| database_open_error(&search_path, err))?;
        let search = SearchReader::open_current(&search_path, &base)
            .ok()
            .flatten();
        let search_options = SearchOptions {
            project_name_tokens: Some(derive_project_name_tokens(&root)),
            ..SearchOptions::default()
        };
        Ok(IndexedProject {
            root,
            db_path,
            search_path,
            graph,
            base: Some(base),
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

fn open_base_stack(
    bottom_db: &Path,
    upper: &[PathBuf],
    db_of: &dyn Fn(&Path) -> PathBuf,
) -> Result<Box<dyn OverlayBase>, String> {
    let mut below: Box<dyn OverlayBase> = Box::new(
        Store::open_reader(bottom_db).map_err(|err| database_open_error(bottom_db, err))?,
    );
    for base_root in upper.iter().rev() {
        let path = db_of(&canonical_path(base_root));
        below = Box::new(
            LayeredStore::open_reader(&path, below).map_err(|err| database_open_error(&path, err))?,
        );
    }
    Ok(below)
}

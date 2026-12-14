//! Open a plain index at the default or requested location.
use crate::database_open_error::database_open_error;
use crate::stat_index::stat_index;
use crate::IndexedProject;
use graph::graph::store_reader::StoreGraph;
use search::search::corpus::SearchReader;
use search::search::rank::{NodeCatalog, SearchOptions};
use search::search::scoring::derive_project_name_tokens;
use shared_paths::canonical_path;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use store::location::{database_path, database_path_in};

impl IndexedProject {
    /// Open the index of the project at `root` for reading: the database at `database_path(root)` (the data folder
    /// the server process's `CCTING_DIR` names),
    /// opened by `open_at` with its sidecar and the root's name tokens.
    /// This is a plain index; `open_overlay` opens an overlay over its base stack, and `open_in` opens the index in a
    /// named data folder.
    ///
    /// The error is `open_at`'s: "Could not open the Ting database at <path>: <reason>." when there is no index
    /// file, it is not a Ting index of this format, or it cannot be read.
    pub fn open(root: &Path) -> Result<IndexedProject, String> {
        let root = canonical_path(root);
        let db_path = database_path(&root);
        IndexedProject::open_at(root, db_path)
    }

    /// Open the index of the project at `root` for reading from the data folder `folder`, the folder name the request
    /// carries (spec rule 39): the database at `database_path_in(root, folder)`, opened by `open_at` with the sidecar
    /// beside it. None or blank is the store's default folder, as `database_path_in` gives it. The server process's own
    /// data-folder variable is never read. The error is `open_at`'s, naming the database in that folder.
    pub fn open_in(root: &Path, folder: Option<&str>) -> Result<IndexedProject, String> {
        let root = canonical_path(root);
        let db_path = database_path_in(&root, folder);
        IndexedProject::open_at(root, db_path)
    }

    /// Open, for reading, the plain index at `db_path` of the project at the canonical `root`: the database through
    /// `StoreGraph::open`, then its search sidecar beside `db_path` (`SearchReader::open`), and the project's name
    /// tokens for the search (`derive_project_name_tokens`). The stat is taken first, so a write landing during the
    /// open makes the recorded stat older than what was read, never newer. Search reads its own sidecar and offers no
    /// layer ids; an overlay file is refused here (`StoreError::OverlayNeedsBase`).
    ///
    /// An error, in the form of the fork's `DatabaseOpenError` ("Could not open the Ting database at <path>:
    /// <reason>.", the store's reason in place of SQLite's message, without its result code and hint), when there is
    /// no index file, it is not a Ting index of this format, or it cannot be read. A sidecar that cannot be read is
    /// not an error here: the project opens without one and `search` reports it.
    pub(super) fn open_at(root: PathBuf, db_path: PathBuf) -> Result<IndexedProject, String> {
        let opened_stat = stat_index(&db_path);
        let graph = StoreGraph::open(&db_path).map_err(|err| database_open_error(&db_path, err))?;
        let search = SearchReader::open(&db_path).ok().flatten();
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
            search: Mutex::new(search),
            catalog: Mutex::new(NodeCatalog::default()),
            search_options,
            sources: source_files::DiskSource,
            opened_stat,
        })
    }
}

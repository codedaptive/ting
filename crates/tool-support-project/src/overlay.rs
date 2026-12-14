//! Open the overlay above its base stack.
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
use store::{LayeredStore, OverlayBase, Store};

impl IndexedProject {
    /// Open, for reading, the overlay at `overlay_root` over its base stack `bases`, top first: `bases[0]` is the
    /// overlay's own base and the last entry is a full index. The bottom index opens with `Store::open_reader`, each
    /// base above it with `LayeredStore::open_reader` over the one below, and the overlay database
    /// (`database_path(overlay_root)`) with `LayeredStore::open_reader` over the top base, as the graph's store. Every
    /// layer's database is at `database_path` of its root (`open_overlay_in` takes a named data folder instead). Its
    /// reads answer the merged view; status answers on an overlay
    /// with merged counts, the bottom index's sidecar flag, the overlay file's size and no pending-changes figure.
    /// A second reader on the bottom index serves `layer_ids`, and search reads the bottom index's sidecar, since no
    /// layer has one of its own (search offers the ids of the nodes the layers hold over the bottom index beside its
    /// hits). The search settings take the overlay root's name tokens. The overlay's stat is taken first, as `open`
    /// takes it. An empty `bases` opens `overlay_root` as a plain index (`open`).
    ///
    /// An error in `open`'s form ("Could not open the Ting database at <path>: <reason>.", with the path of the
    /// database refused) when a layer has no index file (`StoreError::NoIndex`), the bottom entry is itself an
    /// overlay (`StoreError::OverlayNeedsBase`), the overlay or an upper base is not an overlay
    /// (`StoreError::NotAnOverlay`), or a layer is not of this format (`StoreError::SchemaVersion`).
    /// Whether each layer's pin still matches the layer below is not checked here: each read through the graph checks
    /// it and fails with `StoreError::StaleLayer`, and a tool's one-state answer then gives the catch-up guidance in
    /// place of entries (`stale_layer_states`, `stale_layer_answer`).
    pub fn open_overlay(overlay_root: &Path, bases: &[PathBuf]) -> Result<IndexedProject, String> {
        IndexedProject::open_overlay_at(overlay_root, bases, &database_path)
    }

    /// Open, for reading, the overlay at `overlay_root` over its base stack `bases`, top first, as `open_overlay`
    /// does, with every layer's database, bases included, in the data folder `folder` the request carries (spec rule
    /// 39): `database_path_in(layer root, folder)`, None or blank being the store's default folder. A layer with no index in that
    /// folder is refused as no index; no other folder is tried. An empty `bases` opens `overlay_root` as a plain index
    /// (`open_in`). The server process's own data-folder variable is never read.
    pub fn open_overlay_in(
        overlay_root: &Path,
        bases: &[PathBuf],
        folder: Option<&str>,
    ) -> Result<IndexedProject, String> {
        IndexedProject::open_overlay_at(overlay_root, bases, &|root| database_path_in(root, folder))
    }

    /// Open, for reading, the overlay at `overlay_root` over its base stack `bases`, top first, as `open_overlay`
    /// describes, with each layer's database at `db_of(canonical layer root)`: the overlay's own, every base's, and
    /// the bottom index's, whose sidecar search reads. An empty `bases` opens `overlay_root` as a plain index at
    /// `db_of(canonical overlay_root)` (`open_at`). A layer with no index at its `db_of` path is refused as no index.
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
        let below = open_base_stack(&search_path, upper, db_of)?;
        let layered =
            LayeredStore::open_reader(&db_path, below).map_err(|err| database_open_error(&db_path, err))?;
        let graph = StoreGraph::from_store(layered.into_store());
        let base = Store::open_reader(&search_path).map_err(|err| database_open_error(&search_path, err))?;
        let search = SearchReader::open(&search_path).ok().flatten();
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
            search: Mutex::new(search),
            catalog: Mutex::new(NodeCatalog::default()),
            search_options,
            sources: source_files::DiskSource,
            opened_stat,
        })
    }
}

/// The base stack opened for reading: the bottom index at `bottom_db` with `Store::open_reader`, then each of `upper`
/// (top first) from the last up to the first with `LayeredStore::open_reader` over the layer below it, each at
/// `db_of(canonical base root)`.
fn open_base_stack(
    bottom_db: &Path,
    upper: &[PathBuf],
    db_of: &dyn Fn(&Path) -> PathBuf,
) -> Result<Box<dyn OverlayBase>, String> {
    let mut below: Box<dyn OverlayBase> =
        Box::new(Store::open_reader(bottom_db).map_err(|err| database_open_error(bottom_db, err))?);
    for base_root in upper.iter().rev() {
        let path = db_of(&canonical_path(base_root));
        below = Box::new(LayeredStore::open_reader(&path, below).map_err(|err| database_open_error(&path, err))?);
    }
    Ok(below)
}

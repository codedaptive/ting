use crate::Stack;
use graph_api::LayerDepth;
use persistence_kit::TypedValue;
use shared::Node;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::Mutex;
use store_handle::Store;
use store_kit::LayerId;
use store_kit::StoreError;
use store_graph_adapter::native::OverlayBase;
use store_types::EdgeKey;
use store_types::ReferenceKey;

impl Stack {
    /// The layer of `overlay` over `base`: one deeper than the base, with no `ShadowedReads` built yet.
    /// `LayeredStore::create`, `LayeredStore::open` and `LayeredStore::open_reader` make or check the file before
    /// calling it.
    pub fn new(overlay: Store, base: Box<dyn OverlayBase>) -> Stack {
        Stack { overlay, depth: LayerDepth::layer_depth(&*base) + 1, base, shadow_cache: Mutex::new(None) }
    }
}

impl Stack {
    /// `Ok` when the overlay's pin equals the base's current content revision; otherwise
    /// `StoreError::StaleLayer` naming this layer, with the pin (`None` when there is none) and the base's revision.
    /// A base that is itself a stale overlay fails here with its own error, naming itself. Every read runs it first
    /// (a stack never answers from mixed revisions); writes do not.
    pub fn require_current_pin(&self) -> Result<(), StoreError> {
        let pinned = self.base_pin()?;
        let base = self.base.content_revision()?;
        if pinned == Some(base) {
            Ok(())
        } else {
            Err(StoreError::StaleLayer { layer: LayerId::new(self.overlay.path()), pinned, base })
        }
    }
}

/// The paths `overlay` holds a `files` row for, with the paths its `path_tombstones` delete: the base's file record
/// for each of them is not part of the stack's answer (a file the overlay holds replaces the base's, a tombstoned one
/// is gone), and nor is its content unless the path is a stat path (`stat_paths`).
pub fn shadowed_paths(overlay: &Store) -> Result<BTreeSet<String>, StoreError> {
    let tombstones = store_handle::database(overlay)
        .rows()
        .query_projected("path_tombstones", &["path"], None, &[], None, None)
        .map_err(StoreError::Kit)?;
    let mut paths: BTreeSet<String> = tombstones
        .into_iter()
        .filter_map(|row| match row.get("path") {
            Some(TypedValue::Text(path)) => Some(path.clone()),
            _ => None,
        })
        .collect();
    paths.extend(overlay.all_files()?.into_iter().map(|file| file.path));
    Ok(paths)
}

/// The base rows one overlay hides, so a merged read can drop them from the base's answer. A single index's file
/// delete removes the file's nodes, every edge from or to them, the references from them and the file's BM25 counts
/// (`delete_rows_of_file`); a content-shadowed path hides the same in the base. A single index's node write replaces
/// the row of a stored id (`insert_nodes`) and keeps its edges and references, so an overlay node whose id the base
/// shows at a path the overlay does not content-shadow hides that base node row alone. Every path in `paths` hides
/// the base's file record (the overlay's record or tombstone answers for it); a path in `paths` and not in
/// `stat_paths` hides the base's content there too. Its parts:
/// - `paths`: the overlay's files and tombstones (`shadowed_paths`);
/// - `stat_paths`: the paths of `paths` whose overlay record is a stat record (`stat_paths`): the base's nodes, edges
///   and references there stay visible;
/// - `nodes`: the base's nodes at the content-shadowed paths (`paths` less `stat_paths`), as the base answers them;
/// - `replaced`: the base's nodes elsewhere whose id the overlay holds, as the base answers them. `nodes` is taken
///   from the overlay's paths alone, so once such a node's base path is tombstoned too, the node lands in `nodes`
///   and its base edges and references are hidden, where a single index keeps them. That needs one node id written
///   at two paths, which a synthetic id can be and an extracted id (it hashes its file path) is not;
/// - `edge_overrides`: the base edge keys the overlay's `edge_overrides` hide;
/// - `reference_overrides`: the base reference keys the overlay's `reference_overrides` hide;
/// - `in_place`: the overlay's copies of overridden base rows, each mapped to the id of the base row it was copied
///   from and answers in place of (`in_place_references`, by the copy's recorded ordinal).
///
/// An overlay is a few files, so the set is small. Made by `LayeredStore::unpinned_shadow`, read through
/// `LayeredStore::shadowed_reads`; it records the base rows hidden by the overlay.
pub struct ShadowedReads {
    pub paths: BTreeSet<String>,
    pub stat_paths: BTreeSet<String>,
    pub nodes: Vec<Node>,
    pub node_ids: HashSet<String>,
    pub replaced: Vec<Node>,
    pub replaced_ids: HashSet<String>,
    pub edge_overrides: HashSet<EdgeKey>,
    pub reference_overrides: HashSet<ReferenceKey>,
    pub in_place: HashMap<i64, i64>,
}

impl Stack {
    /// `StoreError::StaleLayer` when the overlay is not pinned to the base's current content revision
    /// (`require_current_pin`); otherwise the `ShadowedReads` of the overlay as it is now. Every merged read starts
    /// here. The set (`unpinned_shadow`) is cached under (pin, overlay content revision): every table it reads is a
    /// content table, so an overlay write moves the key, as does a re-pin; and while the pin matches, the base has
    /// not moved either.
    pub fn shadowed_reads(&self) -> Result<Arc<ShadowedReads>, StoreError> {
        self.require_current_pin()?;
        let key = (self.base_pin()?, self.overlay.content_revision()?);
        let mut cache = self.shadow_cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((cached, shadow)) = &*cache {
            if *cached == key {
                return Ok(Arc::clone(shadow));
            }
        }
        let shadow = Arc::new(self.unpinned_shadow()?);
        *cache = Some((key, Arc::clone(&shadow)));
        Ok(shadow)
    }
}

impl ShadowedReads {
    /// Whether the base's nodes, edges and references at `path` are hidden: the path is shadowed and its overlay
    /// record is not a stat record.
    pub fn hides_content(&self, path: &str) -> bool {
        self.hides_path(path) && !self.stat_paths.contains(path)
    }
}

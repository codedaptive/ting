use crate::IndexRead;
use crate::SegmentVocabReads;
use crate::SyncReads;
use crate::TopLevelSignatureNodes;
use crate::TopLevelSignatureReads;
use shared::Edge;
use shared::UnresolvedReference;
use std::collections::BTreeMap;
use store_kit::StoreError;
use store_types::LayerState;

/// The per-path parts of a layer's `failed_parse_count`, `no_extractor_count`, `fallback_only_count` and the last
/// two's by-extension maps, each by the same per-file rule as its whole, so a layer above can take away what it
/// shadows exactly as the base counted it. `FileReads::size_exceeded_paths` has no `_at` part: it lists paths, so the
/// layer above filters the base's by `ShadowedReads::hides_path`.
pub trait FailedParseCountAt {
    /// Of the files rows the layer shows at `paths`, how many its `failed_parse_count` counts. Repeated paths count
    /// once; a path with no row counts nothing.
    fn failed_parse_count_at(&self, paths: &[&str]) -> Result<usize, StoreError>;

    /// Of the files rows the layer shows at `paths`, how many its `no_extractor_count` counts. Repeated paths count
    /// once; a path with no row counts nothing.
    fn no_extractor_count_at(&self, paths: &[&str]) -> Result<usize, StoreError>;

    /// Of the files rows the layer shows at `paths`, how many its `fallback_only_count` counts. Repeated paths count
    /// once; a path with no row counts nothing.
    fn fallback_only_count_at(&self, paths: &[&str]) -> Result<usize, StoreError>;

    /// Of the files rows the layer shows at `paths`, those its `no_extractor_counts_by_extension` counts, by
    /// extension. Repeated paths count once; a path with no row counts nothing.
    fn no_extractor_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError>;

    /// Of the files rows the layer shows at `paths`, those its `fallback_only_counts_by_extension` counts, by
    /// extension. Repeated paths count once; a path with no row counts nothing.
    fn fallback_only_counts_by_extension_at(&self, paths: &[&str]) -> Result<BTreeMap<String, usize>, StoreError>;
}

/// A layer's failed references, as its merged view holds them (layered row ids), before any pairing with a node: the
/// layer above pairs them on its own merged view, where a from-node may exist that this layer lacks.
pub trait FailedReferencesBase {
    /// The failed references whose name tail is one of `tails`, not paired with any node and not filtered by whether
    /// their from-node exists. Order is not part of the contract.
    fn failed_references_by_tail_unpaired(&self, tails: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    /// The failed references whose `reference_name` is one of `names` (any kind), not paired with any node and not
    /// filtered by whether their from-node exists. Order is not part of the contract.
    fn failed_references_by_full_name_unpaired(&self, names: &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;
}

/// How deep a layer sits in its stack.
pub trait LayerDepth {
    /// 0 for a full index; one more than its base for an overlay. A `LayeredStore` tags the row ids of its own
    /// rows with its depth, so ids from different layers of one stack never collide.
    fn layer_depth(&self) -> u32;
}

/// The stamps `read_settled` compares to tell whether a write transaction committed or a state key changed while a
/// read ran.
pub trait LayerStamps {
    /// One `(revision, state, copied_in)` per layer, top layer first: the layer's raw `Store::revision` counter, which
    /// moves on every committed write transaction (a job commits in many), its `LayerState` and its own copied-in
    /// mark. The state and the mark catch a `set_metadata`-style commit to one of the four keys they read
    /// (`INDEXED_AT_COMMIT_KEY`, `WRITE_COUNT_KEY`, `INDEX_INCOMPLETE_KEY`, `COPIED_IN_KEY`), which moves no revision;
    /// a `set_metadata` commit to any other key moves no stamp. Raw: no pin is checked, so a base that moved shows as
    /// a moved stamp rather than an error.
    fn layer_stamps(&self) -> Result<Vec<(u64, LayerState, bool)>, StoreError>;
}

/// The base a `LayeredStore`'s overlay applies over: anything the whole read API (`IndexRead`), the segment
/// vocabulary read (`SegmentVocabReads`), the sync reads (`SyncReads`), the top-level signature read
/// (`TopLevelSignatureReads`, its full nodes through `TopLevelSignatureNodes`) and the row-id lookups in its layered
/// id space (`LayeredRowIds`) can read, and that can move across threads as the store it backs can; its stamps
/// (`LayerStamps`) are what `LayeredStore::read_one_state` reads its layers' states from, and its failed-parse,
/// no-extractor and fallback-only counts and maps at given paths (`FailedParseCountAt`) are what a layer above takes
/// away for the paths it shadows; its failed references by tail or full name (`FailedReferencesBase`) it answers
/// unpaired, and the layer above pairs them on its merged view. Sealed by its supertraits `LayerDepth`,
/// `LayeredRowIds`, `LayerStamps`, `TopLevelSignatureNodes`, `FailedParseCountAt` and `FailedReferencesBase`, which
/// code outside the crate cannot name: only `Store` (a full index) and `LayeredStore` implement it, so a stack of
/// overlays composes to any depth over one index.
pub trait OverlayBase:
    IndexRead
    + SegmentVocabReads
    + SyncReads
    + TopLevelSignatureReads
    + Send
    + Sync
    + LayerDepth
    + LayeredRowIds
    + LayerStamps
    + TopLevelSignatureNodes
    + FailedParseCountAt
    + FailedReferencesBase
{
}

/// Row-id lookups in the layered id space the layer's merged reads (`references_from`, `pending_references_after`,
/// `node_catalog_after`) hand out: a base row keeps its id, the layer's own row is `encode(depth, local)`, and an
/// overlay copy that answers in place of a base reference answers with that base row's id (`ShadowedReads::in_place`).
/// Every id taken or handed out is in that space, and only rows the layer shows are answered: a hidden row, or an id
/// naming no row the layer shows, is absent. `Store` answers its own rows (`store_layered_row_ids`); `LayeredStore`
/// answers its merged view (`layered_store_layered_row_ids`). The order of the edge lists is unspecified: callers
/// that need one sort.
pub trait LayeredRowIds {
    /// Every edge of any kind out of any of `sources`, each with its layered row id.
    fn edges_out_of_with_ids(&self, sources: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError>;

    /// Every edge of any kind into any of `targets`, each with its layered row id.
    fn edges_into_with_ids(&self, targets: &[&str]) -> Result<Vec<(i64, Edge)>, StoreError>;

    /// The edge with layered row id `id`, or `None` when the layer shows no edge with that id.
    fn edge_by_row_id(&self, id: i64) -> Result<Option<Edge>, StoreError>;

    /// The reference with layered row id `id`, its `row_id` set to `id`, or `None` when the layer shows no reference
    /// with that id.
    fn reference_by_row_id(&self, id: i64) -> Result<Option<UnresolvedReference>, StoreError>;

    /// `(layered node row id, node id)` for each node of `ids` the layer shows, in no particular order: the `row_id`
    /// its merged node catalog (`node_catalog_after`) gives that node.
    fn node_row_ids(&self, ids: &[&str]) -> Result<Vec<(i64, String)>, StoreError>;
}

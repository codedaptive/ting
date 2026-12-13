use shared::Edge;
use shared::EdgeKind;
use shared::Language;
use shared::NodeKind;
use store_kit::StoreError;
use store_row::CatalogNode;
use store_types::EdgeKey;
use store_types::GraphCounts;

/// The catalog search's sidecar reads today (crates/search/src/search/rank/node_catalog_refresh.rs). On a single
/// layer it answers as the `Store` method of the same name.
pub trait CatalogReads {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError>;
}

/// The row counts. Through this trait, cli-index's status command
/// (crates/cli-index/src/status_command/read_status_facts.rs) reads `counts`, `node_kind_counts` and
/// `file_language_counts`. Graph's `StoreGraphReader` (crates/graph/src/graph/store_reader), resolve's store driver
/// (crates/resolve/src/store_driver/resolve_store_references_with_progress.rs) and the status tool
/// (crates/tool-status/src/handlers/status/read_status_facts_with_measure.rs, which also reads `parsed_file_counts`)
/// call `Store`'s own methods of the same name. On a single layer each method answers as the `Store` method of the
/// same name.
pub trait CountReads {
    fn counts(&self) -> Result<GraphCounts, StoreError>;
    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError>;
    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError>;
    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError>;
    /// `(language, files, parsed)` for each language with at least one file, ordered by the language's text;
    /// `Store` answers as `Store::parsed_file_counts`.
    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError>;
}

/// The edge lookups readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis (crates/resolve/src/synthesis), graph's `StoreGraphReader`
/// (crates/graph/src/graph/store_reader) and tool-grep. On a single layer each method answers as the `Store`
/// method of the same name. On a `LayeredStore`, `edges_out_of` and `edges_into` answer ordered by (endpoint, kind),
/// ties base rows first and then overlay rows, each layer's rows in the order that layer answered; `edges_of_kind`
/// answers base rows then overlay rows, each in `edges.id` order.
pub trait EdgeReads {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
    /// The edges of any of `kinds` (every kind when empty), in row (`edges.id`) order; `Store` answers as
    /// `Store::edges_of_kind`. `Store` and `LayeredStore` both implement it.
    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError>;
}

/// The edge writes a writer makes: deleting edges by `EdgeKey`, and the watermark. `Store::delete_edges_by_id`, which
/// names edges by row id, is inherent on `Store`, outside this trait. On a single layer each method answers as the
/// `Store` method of the same name.
pub trait EdgeWrites {
    fn delete_edges_by_key(&self, keys: &[EdgeKey]) -> Result<usize, StoreError>;

    /// The highest edge id: the rebind's watermark. On a stack it is a layered id, in the id space the
    /// resolution-edge reads hand out. It is a read, kept here rather than in `EdgeReads`, so `IndexRead` does not
    /// change.
    fn max_edge_id(&self) -> Result<i64, StoreError>;
}

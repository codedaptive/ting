use crate::CatalogReads;
use crate::CountReads;
use crate::EdgeReads;
use crate::EdgeWrites;
use crate::FileReads;
use crate::FileWrites;
use crate::IndexLayer;
use crate::ReferenceWrites;
use crate::StatsReads;
use crate::SynthesisWrites;
use shared::Node;
use shared::NodeKind;
use shared::ReferenceKind;
use shared::UnresolvedReference;
use store_kit::StoreError;
use store_types::NameSubstringMatch;
use store_types::NameSubstringOptions;

/// Every read a reader of the index makes, as one bound (`&dyn IndexRead` or `impl IndexRead`). Anything that
/// implements all its parts implements it; `Store` does, as a single layer, and `LayeredStore` does, as a stack of an
/// overlay over its base. `StatsReads` is the BM25 counts.
pub trait IndexRead:
    IndexLayer + NodeReads + EdgeReads + FileReads + ReferenceReads + CountReads + CatalogReads + StatsReads
{
}

impl<
        T: IndexLayer
            + NodeReads
            + EdgeReads
            + FileReads
            + ReferenceReads
            + CountReads
            + CatalogReads
            + StatsReads
            + ?Sized,
    > IndexRead for T
{
}

/// Every write a writer of the index makes through a trait, as one bound (`&dyn IndexWrite` or `impl IndexWrite`).
/// Anything that implements all its parts implements it; `Store` does, as a single layer, and `LayeredStore` does,
/// writing its overlay over a base and answering as a single layer would after the same writes. The rowid-keyed writes
/// (`delete_edges_by_id`, `delete_references_by_row_id`, `park_references`, `replace_edges_with_references`,
/// `persist_resolve_batch`) are inherent on `Store`, outside it; on the overlay write handle
/// (`LayeredStore::into_store`) they take layered row ids.
pub trait IndexWrite: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites {}

impl<T: FileWrites + EdgeWrites + ReferenceWrites + MetadataWrites + SynthesisWrites + ?Sized> IndexWrite for T {}

/// The metadata write a writer makes. On a single layer it answers as the `Store` method of the same name.
pub trait MetadataWrites {
    fn set_metadata(&self, key: &str, value: &str, updated_at: i64) -> Result<(), StoreError>;
}

/// The node lookups readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis and store driver (crates/resolve/src/synthesis, src/store_driver), graph's
/// `StoreGraphReader` (crates/graph/src/graph/store_reader), search's ranking (crates/search/src/search/rank),
/// tool-support, tool-explore and tool-grep. On a single layer each method answers as the `Store` method of the
/// same name.
pub trait NodeReads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError>;
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError>;
}

/// The reference reads the resolver makes today: resolve-base's `StoreContext`
/// (crates/resolve-base/src/store_context/store_context_resolution.rs) and resolve's store driver
/// (crates/resolve/src/store_driver/resolve_store_references_with_progress.rs). The two failed-reference reads have
/// two readers. Tool-orphans' `OrphansStoreOver` (crates/tool-orphans/src/store) calls both: `failed_references_named`
/// through `failed_refs_over`, and `failed_references_from_nodes` in `external_conformances`. Tool-support's
/// `unlinked_reference_sites` (crates/tool-support/src/handlers/symbols/unlinked_reference_sites.rs) calls
/// `failed_references_named` and the inherent `Store::failed_references_with_full_name`. On a single layer each method answers as the `Store` method of the same name; on a
/// `LayeredStore` it answers the merged view in the same order.
pub trait ReferenceReads {
    fn references_from(&self, node_id: &str, kinds: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, StoreError>;
    fn pending_references_after(
        &self,
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
    /// The failed references whose name tail is any of `tails`, each paired with its stored from-node; `Store`
    /// answers as `Store::failed_references_named`.
    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError>;
    /// The failed references of any of `kinds` held by any of `ids`; `Store` answers as
    /// `Store::failed_references_from_nodes`.
    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Result<Vec<UnresolvedReference>, StoreError>;
}

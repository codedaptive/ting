use crate::Store;
use shared::Edge;
use shared::EdgeKind;
use shared::Language;
use shared::Node;
use shared::NodeKind;
use std::collections::BTreeMap;
use store_kit::StoreError;
use store_row::CatalogNode;
use store_graph_adapter::native::CatalogReads;
use store_graph_adapter::native::CountReads;
use store_graph_adapter::native::EdgeReads;
use store_graph_adapter::native::NodeReads;
use store_graph_adapter::native::StatsReads;
use store_types::GraphCounts;
use store_types::NameSubstringMatch;
use store_types::NameSubstringOptions;
use store_types::SearchTotals;

/// Calls the inherent method of the same name.
impl CatalogReads for Store {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, StoreError> {
        Store::node_catalog_after(self, after_row_id, limit)
    }
}

/// Each method calls the inherent method of the same name.
impl CountReads for Store {
    fn counts(&self) -> Result<GraphCounts, StoreError> {
        Store::counts(self)
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, StoreError> {
        Store::node_kind_counts(self)
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, StoreError> {
        Store::edge_kind_counts(self)
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        Store::file_language_counts(self)
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        Store::parsed_file_counts(self)
    }
}

/// Each method calls the inherent method of the same name.
impl NodeReads for Store {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> {
        Store::node_by_id(self, id)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_ids(self, ids)
    }

    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_file(self, file_path)
    }

    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_name(self, name)
    }

    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_qualified_name(self, qualified_name)
    }

    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_lower_name(self, name)
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_kind(self, kind)
    }

    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_name_prefix(self, prefix, limit)
    }

    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        Store::nodes_by_name_substring(self, substring, options)
    }
}

/// Each method calls the inherent method of the same name.
impl EdgeReads for Store {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_out(self, id, kinds)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_in(self, id, kinds)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_out_of(self, ids, kinds)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_into(self, ids, kinds)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        Store::edges_of_kind(self, kinds)
    }
}

/// Each method calls the inherent method of the same name.
impl StatsReads for Store {
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
        Store::search_totals(self, shadowed)
    }

    fn term_document_counts(&self, terms: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>, StoreError> {
        Store::term_document_counts(self, terms, shadowed)
    }

    fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        Store::prefix_document_counts(self, prefixes, shadowed)
    }
}

use crate::Store;
use graph_api::CatalogReads;
use graph_api::CountReads;
use graph_api::EdgeReads;
use graph_api::NodeReads;
use graph_api::StatsReads;
use graph_data::CatalogNode;
use graph_data::GraphCounts;
use graph_data::GraphError;
use graph_data::NameSubstringMatch;
use graph_data::NameSubstringOptions;
use graph_data::SearchTotals;
use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use std::collections::BTreeMap;

/// Calls the inherent method of the same name.
impl CatalogReads for Store {
    fn node_catalog_after(&self, after_row_id: i64, limit: usize) -> Result<Vec<CatalogNode>, GraphError> {
        Ok(Store::node_catalog_after(self, after_row_id, limit)?)
    }
}

/// Each method calls the inherent method of the same name.
impl CountReads for Store {
    fn counts(&self) -> Result<GraphCounts, GraphError> {
        Ok(Store::counts(self)?)
    }

    fn node_kind_counts(&self) -> Result<Vec<(NodeKind, usize)>, GraphError> {
        Ok(Store::node_kind_counts(self)?)
    }

    fn edge_kind_counts(&self) -> Result<Vec<(EdgeKind, usize)>, GraphError> {
        Ok(Store::edge_kind_counts(self)?)
    }

    fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, GraphError> {
        Ok(Store::file_language_counts(self)?)
    }

    fn parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, GraphError> {
        Ok(Store::parsed_file_counts(self)?)
    }
}

/// Each method calls the inherent method of the same name.
impl NodeReads for Store {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, GraphError> {
        Ok(Store::node_by_id(self, id)?)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, GraphError> {
        Ok(Store::nodes_by_ids(self, ids)?)
    }

    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, GraphError> {
        Ok(Store::nodes_by_file(self, file_path)?)
    }

    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, GraphError> {
        Ok(Store::nodes_by_name(self, name)?)
    }

    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, GraphError> {
        Ok(Store::nodes_by_qualified_name(self, qualified_name)?)
    }

    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, GraphError> {
        Ok(Store::nodes_by_lower_name(self, name)?)
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, GraphError> {
        Ok(Store::nodes_by_kind(self, kind)?)
    }

    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, GraphError> {
        Ok(Store::nodes_by_name_prefix(self, prefix, limit)?)
    }

    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, GraphError> {
        Ok(Store::nodes_by_name_substring(self, substring, options)?)
    }
}

/// Each method calls the inherent method of the same name.
impl EdgeReads for Store {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(Store::edges_out(self, id, kinds)?)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(Store::edges_in(self, id, kinds)?)
    }

    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(Store::edges_out_of(self, ids, kinds)?)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(Store::edges_into(self, ids, kinds)?)
    }

    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(Store::edges_of_kind(self, kinds)?)
    }
}

/// Each method calls the inherent method of the same name.
impl StatsReads for Store {
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, GraphError> {
        Ok(Store::search_totals(self, shadowed)?)
    }

    fn term_document_counts(&self, terms: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>, GraphError> {
        Ok(Store::term_document_counts(self, terms, shadowed)?)
    }

    fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, GraphError> {
        Ok(Store::prefix_document_counts(self, prefixes, shadowed)?)
    }
}

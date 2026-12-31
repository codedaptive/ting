use ::shared::Node;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::QualifiedNamePrefixReads;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::search_counts::prefix_range::prefix_range;
use crate::row::node_from_row;

impl Store {
    pub fn nodes_by_qualified_name_prefix(&self, prefix: &str) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return QualifiedNamePrefixReads::nodes_by_qualified_name_prefix(layer, prefix);
        }
        let order = ascending("nodes", &["file_path", "start_line", "id"]);
        let predicate = prefix_range("nodes", "qualified_name", prefix);
        query_mapped(self.rows().as_ref(), "nodes", Some(&predicate), &order, None, node_from_row)
    }
}

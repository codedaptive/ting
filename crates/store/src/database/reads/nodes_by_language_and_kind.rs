use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::database::query::ascending::ascending;
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::node_from_row;
use persistence_kit::StoragePredicate;

impl Store {
    pub fn nodes_by_language_and_kind(
        &self,
        language: Language,
        kind: NodeKind,
    ) -> Result<Vec<Node>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return Ok(NodeReads::nodes_by_kind(layer, kind)?
                .into_iter()
                .filter(|node| node.language == language)
                .collect());
        }
        let predicate = StoragePredicate::And(vec![
            text_eq("nodes", "language", language.as_str()),
            text_eq("nodes", "kind", kind.as_str()),
        ]);
        let order = ascending("nodes", &["file_path", "start_line", "id"]);
        query_mapped(
            self.rows().as_ref(),
            "nodes",
            Some(&predicate),
            &order,
            None,
            node_from_row,
        )
    }
}

use super::ContextReads;
use ::shared::{Language, Node, NodeKind};
use ::store::{Store, StoreError};

impl ContextReads for Store {
    fn nodes_by_language_and_kind(&self, language: Language, kind: NodeKind) -> Result<Vec<Node>, StoreError> {
        Store::nodes_by_language_and_kind(self, language, kind)
    }
}

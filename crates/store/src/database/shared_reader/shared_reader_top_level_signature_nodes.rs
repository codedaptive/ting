use ::shared::{Language, Node, NodeKind};
use crate::database::base::store_error::StoreError;
use crate::database::overlay::top_level_signature_nodes::TopLevelSignatureNodes;
use super::shared_reader::SharedReader;

impl TopLevelSignatureNodes for SharedReader {
    fn top_level_signature_nodes(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<Node>, StoreError> {
        self.pick().top_level_signature_nodes(kinds, languages, names)
    }
}

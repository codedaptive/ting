use ::shared::{Language, NodeKind};
use crate::TopLevelSignatureReads;
use crate::database::base::store_error::StoreError;
use super::shared_reader::SharedReader;

impl TopLevelSignatureReads for SharedReader {
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, StoreError> {
        self.pick().top_level_signatures_mentioning(kinds, languages, names)
    }
}

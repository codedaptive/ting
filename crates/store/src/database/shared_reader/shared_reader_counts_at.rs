use ::shared::Language;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::overlay::counts_at::CountsAt;
use std::collections::HashSet;
use super::shared_reader::SharedReader;

impl CountsAt for SharedReader {
    fn file_language_counts_at(&self, paths: &[&str]) -> Result<Vec<(Language, usize)>, StoreError> {
        self.pick().file_language_counts_at(paths)
    }

    fn pending_count_hidden(
        &self,
        node_ids: &HashSet<String>,
        overrides: &HashSet<ReferenceKey>,
    ) -> Result<usize, StoreError> {
        self.pick().pending_count_hidden(node_ids, overrides)
    }
}

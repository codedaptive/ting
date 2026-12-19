use std::collections::HashSet;

use ::shared::Language;

use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;

pub trait CountsAt {
    fn file_language_counts_at(&self, paths: &[&str]) -> Result<Vec<(Language, usize)>, StoreError>;

    fn pending_count_hidden(
        &self,
        node_ids: &HashSet<String>,
        overrides: &HashSet<ReferenceKey>,
    ) -> Result<usize, StoreError>;

    fn latest_indexed_at_excluding(
        &self,
        held_paths: &dyn Fn(&[&str]) -> Result<HashSet<String>, StoreError>,
    ) -> Result<Option<i64>, StoreError>;
}

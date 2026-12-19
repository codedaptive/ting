use std::collections::{HashMap, HashSet};

use ::shared::Language;

use super::count_hidden_pending_pages::count_hidden_pending_pages;
use super::counts_at::CountsAt;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::layered::{FileReads, ReferenceReads};

const PENDING_PAGE: usize = 1000;

impl CountsAt for LayeredStore {
    fn file_language_counts_at(&self, paths: &[&str]) -> Result<Vec<(Language, usize)>, StoreError> {
        let mut counts = HashMap::new();
        for path in paths.iter().copied().collect::<HashSet<_>>() {
            if let Some(file) = self.file_by_path(path)? {
                *counts.entry(file.language).or_insert(0) += 1;
            }
        }
        Ok(Language::ALL.iter().filter_map(|lang| counts.get(lang).map(|n| (*lang, *n))).collect())
    }

    fn pending_count_hidden(
        &self,
        node_ids: &HashSet<String>,
        overrides: &HashSet<ReferenceKey>,
    ) -> Result<usize, StoreError> {
        count_hidden_pending_pages(
            PENDING_PAGE,
            |after, limit| self.pending_references_after(after, limit, None),
            |row| node_ids.contains(&row.from_node_id) || overrides.contains(&ReferenceKey::from(row)),
        )
    }

    fn latest_indexed_at_excluding(
        &self,
        held_paths: &dyn Fn(&[&str]) -> Result<HashSet<String>, StoreError>,
    ) -> Result<Option<i64>, StoreError> {
        let files = self.all_files()?;
        let paths: Vec<_> = files.iter().map(|file| file.path.as_str()).collect();
        let excluded = held_paths(&paths)?;
        Ok(files.into_iter()
            .filter(|file| !excluded.contains(&file.path))
            .map(|file| file.indexed_at)
            .max())
    }
}

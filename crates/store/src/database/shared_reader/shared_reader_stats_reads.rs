use crate::StatsReads;
use crate::database::base::store_error::StoreError;
use crate::database::search_counts::search_totals::SearchTotals;
use std::collections::BTreeMap;
use super::shared_reader::SharedReader;

impl StatsReads for SharedReader {
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, StoreError> {
        self.pick().search_totals(shadowed)
    }

    fn term_document_counts(
        &self,
        terms: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        self.pick().term_document_counts(terms, shadowed)
    }

    fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, StoreError> {
        self.pick().prefix_document_counts(prefixes, shadowed)
    }
}

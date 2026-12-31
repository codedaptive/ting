use super::hidden_totals::HiddenTotals;
use super::layered_store::LayeredStore;
use crate::StoreError;

impl LayeredStore {
    pub(super) fn full_hidden_totals(&self) -> Result<HiddenTotals, StoreError> {
        let shadow = self.unpinned_shadow()?;
        let mut totals = self.hidden_parsed_counts(&shadow)?;
        for node in shadow.nodes.iter().chain(&shadow.replaced) {
            *totals.nodes.entry(node.kind).or_default() += 1;
        }
        let (hidden, duplicates) = self.collect_hidden_edges(&shadow)?;
        for edge in hidden.iter().chain(&duplicates) {
            *totals.edges.entry(edge.kind).or_default() += 1;
        }
        for (language, count) in self.hidden_file_counts(&shadow)? {
            totals.files.insert(language, i64::try_from(count).unwrap_or(i64::MAX));
        }
        let pending = self.hidden_pending_count(&shadow, self.base.counts()?.pending_references)?;
        totals.pending = i64::try_from(pending).unwrap_or(i64::MAX);
        Ok(totals)
    }
}

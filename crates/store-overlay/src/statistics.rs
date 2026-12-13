//! `StatsReads for LayeredStore`: the BM25 statistics of a stack.

use crate::LayeredStore;
use graph_api::StatsReads;
use graph_data::node_search_tokens;
use graph_data::GraphError;
use graph_data::SearchTotals;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use store_kit::StoreError;

/// Layers combine by addition: each answer is the base's, net of `shadowed` and of this overlay's own
/// content-shadowed paths (a stat path keeps the base's counts, `ShadowedReads::hides_content`), plus the overlay's,
/// net of `shadowed`; maps add entry by entry. A base node row the overlay replaces
/// (`ShadowedReads::replaced`) at a path not in `shadowed` is counted out of the base's answer by its own tokens
/// (`node_search_tokens`, the tokens its BM25 counts were written from), as a single index's node write replaces its
/// counts. Each runs the pin check (`shadowed_reads`) first.
impl StatsReads for LayeredStore {
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals, GraphError> {
        let below = Below::of(self, shadowed)?;
        let base = self.stack.base.search_totals(&below.path_strs())?;
        let overlay = self.stack.overlay.search_totals(shadowed)?;
        let documents = count(below.replaced.len());
        let tokens = count(below.replaced.iter().map(Vec::len).sum());
        Ok(SearchTotals {
            documents: base.documents.saturating_sub(documents) + overlay.documents,
            tokens: base.tokens.saturating_sub(tokens) + overlay.tokens,
        })
    }

    fn term_document_counts(&self, terms: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>, GraphError> {
        let below = Below::of(self, shadowed)?;
        let base = self.stack.base.term_document_counts(terms, &below.path_strs())?;
        let base = below.less_replaced(base, |tokens, term| tokens.iter().any(|token| token == term));
        Ok(added(base, self.stack.overlay.term_document_counts(terms, shadowed)?))
    }

    fn prefix_document_counts(
        &self,
        prefixes: &[&str],
        shadowed: &[&str],
    ) -> Result<BTreeMap<String, u64>, GraphError> {
        let below = Below::of(self, shadowed)?;
        let base = self.stack.base.prefix_document_counts(prefixes, &below.path_strs())?;
        let base = below.less_replaced(base, |tokens, prefix| {
            if prefix.is_empty() {
                !tokens.is_empty()
            } else {
                tokens.iter().any(|token| token.starts_with(prefix))
            }
        });
        Ok(added(base, self.stack.overlay.prefix_document_counts(prefixes, shadowed)?))
    }
}

/// What the base's counts must leave out: the `paths` content-shadowed by the layers above `layer` (`shadowed`) and
/// by `layer` itself, and the tokens of each base node row `layer` replaces at a path not in `shadowed`.
struct Below {
    paths: Vec<String>,
    replaced: Vec<Vec<String>>,
}

impl Below {
    /// The `Below` of `layer` under `shadowed`. Runs the pin check.
    fn of(layer: &LayeredStore, shadowed: &[&str]) -> Result<Below, StoreError> {
        let shadow = layer.stack.shadowed_reads()?;
        let mut paths: BTreeSet<String> = shadow.paths.difference(&shadow.stat_paths).cloned().collect();
        paths.extend(shadowed.iter().map(|path| path.to_string()));
        let replaced = shadow
            .replaced
            .iter()
            .filter(|node| !shadowed.contains(&node.file_path.as_str()))
            .map(node_search_tokens)
            .collect();
        Ok(Below { paths: paths.into_iter().collect(), replaced })
    }

    fn path_strs(&self) -> Vec<&str> {
        self.paths.iter().map(String::as_str).collect()
    }

    /// `counts` with each entry less the replaced rows `matches` counts under its key.
    fn less_replaced(
        &self,
        mut counts: BTreeMap<String, u64>,
        matches: impl Fn(&[String], &str) -> bool,
    ) -> BTreeMap<String, u64> {
        for (key, total) in counts.iter_mut() {
            let replaced = self.replaced.iter().filter(|tokens| matches(tokens, key)).count();
            *total = total.saturating_sub(count(replaced));
        }
        counts
    }
}

/// `rows` as a BM25 count.
fn count(rows: usize) -> u64 {
    u64::try_from(rows).unwrap_or(u64::MAX)
}

/// `base` with each of `overlay`'s counts added to its entry.
fn added(mut base: BTreeMap<String, u64>, overlay: BTreeMap<String, u64>) -> BTreeMap<String, u64> {
    for (key, count) in overlay {
        *base.entry(key).or_insert(0) += count;
    }
    base
}

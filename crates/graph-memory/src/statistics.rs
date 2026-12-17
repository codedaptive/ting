use crate::{MemoryGraph, Result};
use graph_api::StatsReads;
use fts_tokens::node_search_tokens;
use graph_data::SearchTotals;
use std::collections::BTreeMap;

impl MemoryGraph {
    fn documents(&self, shadowed: &[&str], mut visit: impl FnMut(Vec<String>)) {
        for (_, node) in &self.rows().nodes {
            if !shadowed.contains(&node.file_path.as_str()) {
                visit(node_search_tokens(node));
            }
        }
    }

    fn frequencies(
        &self,
        terms: &[&str],
        shadowed: &[&str],
        matches: fn(&str, &str) -> bool,
    ) -> Result<BTreeMap<String, u64>> {
        let mut counts: BTreeMap<_, _> = terms.iter().map(|s| (s.to_string(), 0)).collect();
        self.documents(shadowed, |tokens| {
            for (term, count) in &mut counts {
                if tokens.iter().any(|token| matches(token, term)) {
                    *count += 1;
                }
            }
        });
        Ok(counts)
    }
}

impl StatsReads for MemoryGraph {
    fn search_totals(&self, shadowed: &[&str]) -> Result<SearchTotals> {
        let mut totals = SearchTotals::default();
        self.documents(shadowed, |tokens| {
            totals.documents += 1;
            totals.tokens += tokens.len() as u64;
        });
        Ok(totals)
    }

    fn term_document_counts(&self, terms: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>> {
        self.frequencies(terms, shadowed, |token, term| token == term)
    }

    fn prefix_document_counts(&self, prefixes: &[&str], shadowed: &[&str]) -> Result<BTreeMap<String, u64>> {
        self.frequencies(prefixes, shadowed, |token, prefix| token.starts_with(prefix))
    }
}

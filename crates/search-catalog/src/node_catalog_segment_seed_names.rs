//! `NodeCatalog::segment_seed_names`: names from the segment vocabulary that carry the query's words (the fork's
//! `getSegmentMatches`, index.ts:2693-2781).

use std::collections::{HashMap, HashSet};

use name_segments::split_identifier_segments;

use super::NodeCatalog;
use search_segments::segment_lookup_variants;
use search_text::js_length;

impl NodeCatalog {
    /// Names that carry two or more of `words` (each word's lookup variants folded to it), most words first, then
    /// shortest, then by name, cut to 24 (queries.ts:1174). Only when none does: for the two rarest words of five or
    /// more characters whose segment holds 2 to 25 names (queries.ts:1210), the 12 shortest of those names
    /// (queries.ts:1227), of which those with two or more segments (index.ts:2746) count. Every vocabulary name counts,
    /// including names whose nodes are gone; the caller checks each against the nodes before its own cap.
    /// Deduplicated, uncapped.
    pub fn segment_seed_names(&self, words: &[String]) -> Vec<String> {
        let mut variants: Vec<(String, String)> = Vec::new();
        for word in words {
            for variant in segment_lookup_variants(word) {
                if !variants.iter().any(|(v, _)| v == &variant) {
                    variants.push((variant, word.clone()));
                }
            }
        }
        let mut names: HashMap<String, HashSet<String>> = HashMap::new();
        for (variant, word) in &variants {
            for name in self.segment_vocab.get(variant).into_iter().flatten() {
                names.entry(name.clone()).or_default().insert(word.clone());
            }
        }
        let mut candidates = names
            .into_iter()
            .filter(|(_, words)| words.len() >= 2)
            .collect::<Vec<_>>();
        // SQL's grouped name order settles equal coverage/length ties before the facade's UTF-16 re-sort.
        candidates.sort_by(|a, b| {
            b.1.len()
                .cmp(&a.1.len())
                .then(a.0.chars().count().cmp(&b.0.chars().count()))
                .then(a.0.cmp(&b.0))
        });
        candidates.truncate(24);
        if candidates.is_empty() {
            let mut rare = variants
                .iter()
                .filter(|(_, word)| js_length(word) >= 5)
                .filter_map(|(variant, word)| {
                    self.segment_vocab
                        .get(variant)
                        .filter(|names| (2..=25).contains(&names.len()))
                        .map(|names| (variant, word, names))
                })
                .collect::<Vec<_>>();
            rare.sort_by(|a, b| a.2.len().cmp(&b.2.len()).then(a.0.cmp(b.0)));
            for (_, word, names) in rare.into_iter().take(2) {
                let mut names = names.iter().collect::<Vec<_>>();
                names.sort_by_key(|name| name.chars().count());
                for name in names.into_iter().take(12) {
                    if split_identifier_segments(name).len() >= 2 {
                        candidates.push((name.clone(), HashSet::from([word.clone()])));
                    }
                }
            }
        }
        candidates.sort_by(|a, b| {
            b.1.len()
                .cmp(&a.1.len())
                .then(js_length(&a.0).cmp(&js_length(&b.0)))
        });
        let mut seen = HashSet::new();
        candidates
            .into_iter()
            .filter_map(|(name, _)| seen.insert(name.clone()).then_some(name))
            .collect()
    }
}

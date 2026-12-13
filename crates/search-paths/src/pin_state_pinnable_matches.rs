//! `PinState::pinnable_matches`: the fork's `pinnableMatches` and `narrowBySymbols` (query-paths.ts).

use std::collections::HashSet;

use super::basename_stems::slash_basename;
use super::pin_state::PinState;
use super::query_symbol_tokens::query_symbol_tokens;
use crate::QuerySetAsideMatch;

impl PinState<'_> {
    /// The matches of `span` to pin, or None when they are over the per-span budget. Several matches are first
    /// narrowed to those defining a symbol the query names; when that narrows into budget, the rest are recorded
    /// as set aside. A basename two directories share is meant as the one defining the named symbols.
    pub(super) fn pinnable_matches(
        &mut self,
        span: &str,
        matches: Vec<String>,
    ) -> Option<Vec<String>> {
        let narrowed = if matches.len() > 1 {
            self.narrow_by_symbols(&matches)
        } else {
            None
        };
        if let Some(narrowed) = narrowed {
            if narrowed.len() <= self.max_matches_per_span {
                self.set_aside.push(QuerySetAsideMatch {
                    span: span.to_string(),
                    files: matches
                        .iter()
                        .filter(|m| !narrowed.contains(m))
                        .cloned()
                        .collect(),
                });
                return Some(narrowed);
            }
        }
        (matches.len() <= self.max_matches_per_span).then_some(matches)
    }

    /// The matches defining at least one of the query's precise symbol tokens, or None when there is no
    /// `symbol_files` lookup, fewer than two matches, or the symbols pick out none or all of them.
    fn narrow_by_symbols(&mut self, matches: &[String]) -> Option<Vec<String>> {
        let symbol_files = self.symbol_files?;
        if matches.len() < 2 {
            return None;
        }
        if self.symbol_tokens.is_none() {
            let basenames: HashSet<String> = self
                .indexed_paths
                .iter()
                .map(|p| slash_basename(p).to_lowercase())
                .collect();
            self.symbol_tokens = Some(query_symbol_tokens(&self.tokens, &basenames));
        }
        let candidates: HashSet<&String> = matches.iter().collect();
        let mut definers: HashSet<String> = HashSet::new();
        for token in self.symbol_tokens.clone().unwrap_or_default() {
            let files = self
                .definers_of
                .entry(token.clone())
                .or_insert_with(|| symbol_files(&token).into_iter().collect());
            definers.extend(files.iter().filter(|f| candidates.contains(f)).cloned());
        }
        if definers.is_empty() || definers.len() == candidates.len() {
            return None;
        }
        Some(
            matches
                .iter()
                .filter(|m| definers.contains(*m))
                .cloned()
                .collect(),
        )
    }
}

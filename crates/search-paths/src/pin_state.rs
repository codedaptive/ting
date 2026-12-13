//! `PinState`: what the passes of `extract_query_paths` share while they read a query.

use super::lower_path_index::LowerPathIndex;
use crate::QueryLineAnchor;
use crate::QuerySetAsideMatch;
use std::collections::{HashMap, HashSet};

/// The query's tokens, the index, the limits and lookups, and what the passes have found so far.
pub(super) struct PinState<'a> {
    pub(super) tokens: Vec<&'a str>,
    pub(super) indexed_paths: &'a [String],
    pub(super) index: LowerPathIndex,
    pub(super) max_pins: usize,
    pub(super) max_matches_per_span: usize,
    pub(super) exists_on_disk: Option<&'a dyn Fn(&str) -> bool>,
    pub(super) symbol_files: Option<&'a dyn Fn(&str) -> Vec<String>>,
    /// Token positions taken out of the query.
    pub(super) consumed: HashSet<usize>,
    pub(super) pinned: Vec<String>,
    pub(super) pinned_seen: HashSet<String>,
    pub(super) unresolved: Vec<String>,
    pub(super) anchors: Vec<QueryLineAnchor>,
    pub(super) set_aside: Vec<QuerySetAsideMatch>,
    /// Token position to the one file it pinned, in the order the passes set them (prose line ranges bind to the
    /// nearest; on a tie, the first set).
    pub(super) single_file_at: Vec<(usize, String)>,
    /// The query's precise symbol tokens, computed the first time a span needs narrowing.
    pub(super) symbol_tokens: Option<Vec<String>>,
    /// `symbol_files` answers, asked once per token.
    pub(super) definers_of: HashMap<String, HashSet<String>>,
}

impl PinState<'_> {
    /// Consume token `i` and pin each of `matches` not pinned yet while the pin budget lasts. When the token named
    /// exactly one file and that file is pinned, it is remembered for prose line ranges and its own line reference
    /// `lines` becomes an anchor.
    pub(super) fn pin(&mut self, i: usize, matches: &[String], lines: Option<(u32, u32)>) {
        self.consumed.insert(i);
        for m in matches {
            if self.pinned_seen.contains(m) || self.pinned.len() >= self.max_pins {
                continue;
            }
            self.pinned_seen.insert(m.clone());
            self.pinned.push(m.clone());
        }
        if let [only] = matches {
            if self.pinned_seen.contains(only) {
                self.single_file_at.push((i, only.clone()));
                if let Some((start, end)) = lines {
                    self.anchors.push(QueryLineAnchor {
                        file: only.clone(),
                        start,
                        end,
                    });
                }
            }
        }
    }
}

//! `PathRelevanceQuery`: the query half of the fork's `scorePathRelevance` (query-utils.ts:239-292), prepared once
//! and used for every candidate path (the fork keeps the last 8 in a cache, #2620; here the caller holds it).

use crate::extract_search_terms;
use crate::normalize_name_token;
use shared_text::is_js_whitespace;
use std::collections::{HashMap, HashSet};

use super::posix_dirname::posix_dirname;
use ::shared_files::is_test_file;
use ::shared_files::posix_basename;

/// A query split for path scoring: each scored word's sub-terms with how often the word occurs, and whether the
/// query is about tests. Made by `PathRelevanceQuery::new`, used by `score`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathRelevanceQuery {
    /// The query has no words at all: every path scores 0.
    pub(super) empty: bool,
    /// Per group of words with the same sub-terms: those sub-terms and the number of words in the group.
    pub(super) words: Vec<(Vec<String>, i32)>,
    /// The lowercased query contains `test` or `spec`.
    pub(super) is_test_query: bool,
}

impl PathRelevanceQuery {
    /// Prepare `query` for path scoring.
    ///
    /// Words are whitespace-separated, in the original case. A word whose normalized form is a project-name token is
    /// dropped when other words remain (#720: the project name is context, not a discriminator). Each word counts
    /// once per path level through any of its sub-terms (`extract_search_terms` without stems: stems would inflate
    /// path scores), so `SuperBizAgent` is one concept, not four; words with the same sub-terms are grouped and
    /// counted.
    pub fn new(query: &str, project_name_tokens: Option<&HashSet<String>>) -> PathRelevanceQuery {
        let all_words: Vec<&str> = query
            .split(is_js_whitespace)
            .filter(|w| !w.is_empty())
            .collect();
        let kept: Vec<&str> = match project_name_tokens {
            Some(tokens) if !tokens.is_empty() => all_words
                .iter()
                .copied()
                .filter(|w| !tokens.contains(&normalize_name_token(w)))
                .collect(),
            _ => all_words.clone(),
        };
        let scored = if kept.is_empty() { &all_words } else { &kept };

        let mut words: Vec<(Vec<String>, i32)> = Vec::new();
        let mut index: HashMap<Vec<String>, usize> = HashMap::new();
        for word in scored {
            let subtokens = extract_search_terms(word, false);
            if subtokens.is_empty() {
                continue;
            }
            match index.get(&subtokens) {
                Some(&i) => words[i].1 += 1,
                None => {
                    index.insert(subtokens.clone(), words.len());
                    words.push((subtokens, 1));
                }
            }
        }
        let query_lower = query.to_lowercase();
        PathRelevanceQuery {
            empty: all_words.is_empty(),
            words,
            is_test_query: query_lower.contains("test") || query_lower.contains("spec"),
        }
    }
}

/// The penalty for an off-target path (a test file for a query not about tests, or a deprioritized path).
const OFF_TARGET_PENALTY: i32 = 15;

impl PathRelevanceQuery {
    /// How well `file_path` matches the query: per word group, +10 × count when a sub-term is in the lowercased
    /// basename, then +5 × count when one is in the directory or else +3 × count when one is anywhere in the path.
    /// Then −15 once when the path is a test file (`is_test_file`) and the query is not about tests, or when the
    /// project `deprioritized` it (#982). Two asymmetries, both deliberate: a deprioritized path is docked even
    /// for a test query (the project said so; the test reading is only inferred), and a path that is both is docked
    /// once. 0 for a query with no words.
    pub fn score(&self, file_path: &str, deprioritized: bool) -> i32 {
        if self.empty {
            return 0;
        }
        let path_lower = file_path.to_lowercase();
        let file_name = posix_basename(file_path).to_lowercase();
        let dir_name = posix_dirname(file_path).to_lowercase();
        let mut score = 0;
        for (subtokens, count) in &self.words {
            let any_in = |text: &str| subtokens.iter().any(|t| text.contains(t.as_str()));
            if any_in(&file_name) {
                score += 10 * count;
            }
            if any_in(&dir_name) {
                score += 5 * count;
            } else if any_in(&path_lower) {
                score += 3 * count;
            }
        }
        if (!self.is_test_query && is_test_file(file_path)) || deprioritized {
            score -= OFF_TARGET_PENALTY;
        }
        score
    }
}

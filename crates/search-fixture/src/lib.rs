//! Search inputs for tests that do not open a database.

mod vocabulary;
pub use vocabulary::Vocabulary;

use fts_tokens::node_search_tokens;
use search_corpus_api::{CorpusRead, Fts5CorpusStats, PhraseMatches};
use shared_model::Node;
use std::collections::BTreeMap;

/// A base corpus that keeps each document's tokens in memory.
pub struct Corpus(Option<BTreeMap<String, Vec<String>>>);

impl Corpus {
    /// Index the current version of each id.
    pub fn new(nodes: &[Node]) -> Self {
        Self(Some(nodes.iter().map(|n| (n.id.clone(), node_search_tokens(n))).collect()))
    }

    /// Invalidate every subsequent read.
    pub fn discard(&mut self) {
        self.0 = None;
    }

    fn documents(&self) -> Result<&BTreeMap<String, Vec<String>>, String> {
        self.0.as_ref().ok_or_else(|| "discarded corpus".into())
    }
}

impl CorpusRead for Corpus {
    fn phrase_matches(&mut self, tokens: &[String], prefix_last: bool) -> Result<PhraseMatches, String> {
        let mut ids = Vec::new();
        for (id, words) in self.documents()? {
            let matches = tokens.iter().enumerate().all(|(i, term)| {
                if prefix_last && i + 1 == tokens.len() {
                    words.iter().any(|w| w.starts_with(term))
                } else {
                    words.contains(term)
                }
            });
            if !tokens.is_empty() && matches {
                ids.push(id.clone());
            }
        }
        Ok(PhraseMatches { base: ids.len(), delta: 0, ids })
    }

    fn corpus_stats(&mut self) -> Result<Fts5CorpusStats, String> {
        let docs = self.documents()?;
        Ok(Fts5CorpusStats { rows: docs.len() as i64, tokens: docs.values().map(|v| v.len() as i64).sum() })
    }
}

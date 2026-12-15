//! The postings and live totals used by the ranker.

mod fts5_corpus_stats;
mod phrase_matches;
pub use fts5_corpus_stats::Fts5CorpusStats;
pub use phrase_matches::PhraseMatches;

/// Read candidates before checking their positions and scoring them.
pub trait CorpusRead {
    /// Find every live id containing all tokens, optionally matching the final token by prefix.
    fn phrase_matches(&mut self, tokens: &[String], prefix_last: bool) -> Result<PhraseMatches, String>;

    /// Count live documents and all tokens in their five columns.
    fn corpus_stats(&mut self) -> Result<Fts5CorpusStats, String>;
}

#[cfg(feature = "contracts")]
pub mod contracts;

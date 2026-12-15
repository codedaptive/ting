//! `SearchReader::phrase_matches`.

use search_corpus_api::{CorpusRead, Fts5CorpusStats, PhraseMatches};
use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;
use super::tier_index::tier_matches;
use super::tier_index::tier_terms_with_prefix;

impl CorpusRead for SearchReader {
    /// The live nodes holding every token of a phrase, after a generation check (`refresh`). `tokens` are the
    /// phrase's unicode61 tokens (`fts_tokens`); with `prefix_last` the last one matches any term it starts (the
    /// fork's `"term"*`), expanded from each tier's own vocabulary. The others match exactly. Each tier answers on
    /// its own: a base id counts unless a later sync retired or replaced it, a delta id only while its delta row is
    /// live. No tokens, or a prefix no term starts with, match nothing.
    ///
    /// The ids are candidates: FTS5 also needs the tokens adjacent and in order within one column, which the Kit
    /// cannot tell (it keeps no positions, docs/MOOT-KIT-ISSUES.md item 9), so ranking checks that on the node's
    /// columns.
    fn phrase_matches(
        &mut self,
        tokens: &[String],
        prefix_last: bool,
    ) -> Result<PhraseMatches, String> {
        let view = refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )?;
        let tier = |index: &Option<_>| {
            index.as_ref().map(|t| {
                let term_lists: Vec<Vec<String>> = tokens
                    .iter()
                    .enumerate()
                    .map(|(at, token)| {
                        if prefix_last && at + 1 == tokens.len() {
                            tier_terms_with_prefix(t, token)
                        } else {
                            vec![token.clone()]
                        }
                    })
                    .collect();
                tier_matches(t, &term_lists)
            })
        };
        let base: Vec<String> = tier(&view.base)
            .unwrap_or_default()
            .into_iter()
            .filter(|id| !view.retired.contains(id))
            .collect();
        let delta: Vec<String> = tier(&view.delta)
            .unwrap_or_default()
            .into_iter()
            .filter(|id| view.delta_live.contains(id))
            .collect();
        let (base_count, delta_count) = (base.len(), delta.len());
        // Disjoint: a delta-live id is also in `retired`, so the base never answers for it.
        let mut ids = base;
        ids.extend(delta);
        ids.sort();
        Ok(PhraseMatches {
            ids,
            base: base_count,
            delta: delta_count,
        })
    }

    /// The corpus totals FTS5's bm25() reads, after a generation check (`refresh_view`): live nodes and their tokens
    /// in all columns, kept by the writer in `search_meta` (the Kit gives no length sum, docs/MOOT-KIT-ISSUES.md
    /// item 13).
    fn corpus_stats(&mut self) -> Result<Fts5CorpusStats, String> {
        let view = refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )?;
        Ok(Fts5CorpusStats {
            rows: view.meta.documents,
            tokens: view.meta.total_tokens,
        })
    }
}

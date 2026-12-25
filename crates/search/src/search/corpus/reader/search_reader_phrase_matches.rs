//! `SearchReader::phrase_matches`.

use super::phrase_matches::PhraseMatches;
use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;
use super::tier_matches::tier_matches;
use super::tier_terms_with_prefix::tier_terms_with_prefix;

impl SearchReader {
    pub fn phrase_matches(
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
        let stamp = view.meta.store_revision.filter(|_| view.meta.content_basis);
        if self.matched_stamp.is_some() && stamp != self.matched_stamp {
            return Err(
                "search sidecar: its stamp moved off the state it was checked at".to_string(),
            );
        }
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
        let mut ids = base;
        ids.extend(delta);
        ids.sort();
        Ok(PhraseMatches {
            ids,
            base: base_count,
            delta: delta_count,
        })
    }
}

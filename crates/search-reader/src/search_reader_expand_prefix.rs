//! `SearchReader::expand_prefix`.

use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;
use super::tier_index::tier_terms_with_prefix;

impl SearchReader {
    /// Every term in the base or delta vocabulary that starts with `prefix`, in ascending byte order, once each:
    /// FTS5's `"prefix"*`. Checks the generations first and loads any changed tier. A term held only by delta nodes
    /// since replaced or removed does not appear; one held only by retired base nodes may, until the next rebuild.
    pub fn expand_prefix(&mut self, prefix: &str) -> Result<Vec<String>, String> {
        let view = refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )?;
        let mut terms: Vec<String> = view
            .base
            .iter()
            .chain(view.delta.iter())
            .flat_map(|tier| tier_terms_with_prefix(tier, prefix))
            .collect();
        terms.sort();
        terms.dedup();
        Ok(terms)
    }
}

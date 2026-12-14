//! Wire direct language calls around ordinary name matching.

use crate::{language_search::ordinary, ReferenceResolver};
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_visibility::gate_language_match;

impl ReferenceResolver<'_> {
    /// Only direct answers still need the language gate. Swift labels apply to either path.
    pub(crate) fn match_name(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        self.with_languages(|languages| {
            let rule = languages.iter().find(|l| l.languages().contains(&r.language));
            let found = match rule.and_then(|l| l.direct(r, self.ctx)) {
                Some(answer) => gate_language_match(answer, r, self.ctx),
                None => ordinary(r, self.ctx, &self.swift, &self.exact, &self.go, languages),
            }?;
            Some(match rule {
                Some(language) => language.finish(found, r, self.ctx),
                None => found,
            })
        })
    }
}

//! `ReferenceResolver::visible_name_match`: the name match, kept only when its target is visible.

use resolve_go_qualifiers::is_go_qualifier_visible;
use crate::reference_resolver::ReferenceResolver;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;

impl ReferenceResolver<'_> {
    /// No ordinary name runner-up after visibility rejection; a retained framework, import or scoped retry may answer.
    /// A Go name written through a package must name a project symbol of that package (`go::is_go_qualifier_visible`,
    /// fork `src/resolution/name-matcher.ts:4194-4200`); a Go target must also be visible from the reference's file
    /// (`is_go_name_visible`, fork `:4251`); Rust uses typed marks.
    pub(crate) fn visible_name_match(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        self.match_name(r).filter(|m| {
            self.ctx.get_node_by_id(&m.target_node_id).is_none_or(|target| {
                is_go_qualifier_visible(&target, r, self.ctx, &self.go)
                    && resolve_visibility::is_visible_target_with_rust(&target, r, self.ctx, &self.rust, &self.go)
            })
        })
    }
}

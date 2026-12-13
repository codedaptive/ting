//! `ReferenceResolver::resolve_member_chain`: resolve a script member chain (`a.b.c()`).

use crate::reference_resolver::ReferenceResolver;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::NodeKind;

impl ReferenceResolver<'_> {
    /// `a.b.c()` in script: through the import only when `a` is a namespace import and the target is a callable or a
    /// value; otherwise nothing (the fork's `matchObjectPathCall`, an object literal hung on a path, is a later feature,
    /// so neither the import nor a name match may link the root).
    pub(crate) fn resolve_member_chain(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        let root = r.reference_name.split('.').next()?;
        if !self.imports?.binds_namespace(r, root, self.ctx) {
            return None;
        }
        let imported = self.via_import(r)?;
        let kind = self.ctx.get_node_by_id(&imported.target_node_id)?.kind;
        let linkable = matches!(
            kind,
            NodeKind::Function
                | NodeKind::Method
                | NodeKind::Class
                | NodeKind::Constant
                | NodeKind::Variable
        );
        linkable.then_some(imported)
    }
}

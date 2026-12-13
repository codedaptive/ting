//! `ReferenceResolver::gate_imports_target`: an `imports` reference names something importable.

use crate::reference_resolver::ReferenceResolver;
use resolve_base_model::types::is_importable_kind;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

impl ReferenceResolver<'_> {
    /// An `imports` answer is dropped when its target is the file's own import statement, or a kind no language
    /// imports (fork `gateTargetKind`, index.ts:4406-4416, with `isImportableKind`, types.ts:580-587). A module path
    /// that names no file reaches the statement itself by its qualified name; left unresolved, the reference is
    /// retried by the sync that adds the file. A member (property, field, method, enum member, parameter) only exists
    /// inside a type, so only the type is imported. A target missing from the context keeps the answer; other
    /// references pass unchanged.
    pub(crate) fn gate_imports_target(
        &self,
        found: Option<ResolvedRef>,
        r: &UnresolvedRef,
    ) -> Option<ResolvedRef> {
        let found = found?;
        if r.reference_kind != ReferenceKind::Edge(EdgeKind::Imports) {
            return Some(found);
        }
        let Some(target) = self.ctx.get_node_by_id(&found.target_node_id) else {
            return Some(found);
        };
        let own_statement = target.kind == NodeKind::Import && target.file_path == r.file_path;
        (!own_statement && is_importable_kind(target.kind)).then_some(found)
    }
}

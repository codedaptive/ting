//! `is_chain_call`: a call on a call's result.

use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// A `calls` reference of TypeScript, TSX, JavaScript, JSX or Python shaped `receiver().member` (fork `CHAIN_SHAPE`,
/// `useStore.getState().reset`, #1683). It names the ROOT's import, not the method's: letting the import strategy see
/// it would bind the call to the imported store constant and the method would never be looked up. Name matching owns
/// the shape.
pub fn is_chain_call(r: &UnresolvedRef) -> bool {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !matches!(
            r.language,
            Language::Typescript
                | Language::Tsx
                | Language::Javascript
                | Language::Jsx
                | Language::Python
        )
    {
        return false;
    }
    let Some((head, member)) = r.reference_name.rsplit_once("().") else {
        return false;
    };
    !head.is_empty()
        && !member.is_empty()
        && member
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

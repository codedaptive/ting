//! `ReferenceResolver::via_rust_path`: a Rust path resolved through the modules.

use crate::reference_resolver::ReferenceResolver;
use resolve_rust_lookup::rust_path_target;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use resolve_base_model::context::ResolutionContext;
use resolve_visibility::gate_language_match;
use resolve_method_on_type::match_scoped_call_chain;
use resolve_type_memo::SwiftMemo;
use shared_model::EdgeKind;
use shared_model::ReferenceKind;

impl ReferenceResolver<'_> {
    /// A Rust reference written as a path (`crate::m::Item`, `self::sub::Item`, `super::m::func`) as the item the path
    /// names through the project's modules (`rust_path_target`), at 0.9 by import: the Rust step of the fork's import
    /// strategy (`resolveRustPathReference`), which the driver asks for Rust. It settles the common-name re-exports
    /// (`pub use self::read::read`) name matching would land on the wrong namesake of. `None` when the path names no
    /// item the project holds (`Widget::new`: no `use` binds `Widget`; `Self::new`; a type's path outside a call), so
    /// those fall through. A call through a type the path walks to, or a `use` binds, is the type's
    /// associated function or variant.
    pub(crate) fn via_rust_path(&self, r: &UnresolvedRef) -> Option<ResolvedRef> {
        if r.language != Language::Rust || !r.reference_name.contains("::") {
            return None;
        }
        let target = rust_path_target(r, RustCx { ctx: self.ctx, memo: &self.rust })?;
        Some(ResolvedRef::new(r, &target.id, 0.9, ResolvedBy::Import))
    }
}

/// The fork's scoped-chain deferred outcome on the prerequisite-ordered context. No ordinary name strategy or
/// import runs here: the returned method must belong to the factory's return type or one of its supertypes.
pub(crate) fn match_rust_scoped_fallback(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<ResolvedRef> {
    if r.language != Language::Rust || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let rule = resolve_rust_receivers::RustResolver { swift, rust: &Default::default() };
    let search = resolve_method_on_type::TypeSearch { memo: swift, resolver: Some(&rule) };
    gate_language_match(match_scoped_call_chain(r, ctx, search), r, ctx)
}

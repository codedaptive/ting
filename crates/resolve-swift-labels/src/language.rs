//! Receiver and scope decisions for Swift.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use resolve_language_api::{LanguageResolver, NameRules, Searches};
use shared_model::Language;
use resolve_receiver_words::split_method_ref;
/// Select the searches used by Swift references.
pub struct SwiftResolver<'a>(pub &'a resolve_type_memo::SwiftMemo);

impl LanguageResolver for SwiftResolver<'_> {
    fn allows_fuzzy(&self) -> bool { true }

    fn languages(&self) -> &[Language] {
        &[Language::Swift]
    }

    fn conformances(&self, owner: &shared_model::Node, ctx: &dyn ResolutionContext) -> Vec<String> {
        resolve_swift_calls::swift_extended_conformances(owner, ctx, self.0)
    }

    fn direct(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        if r.reference_kind != shared_model::ReferenceKind::Edge(shared_model::EdgeKind::Calls) {
            return None;
        }
        if resolve_swift_paths::is_swift_type_path_call(&r.reference_name) {
            return Some(resolve_swift_calls::resolve_swift_type_path_call(r, ctx, self.0));
        }
        if !resolve_swift_calls::is_swift_type_call(&r.reference_name) {
            return None;
        }
        resolve_swift_calls::resolve_swift_type_call(r, ctx, self.0, &|decl| crate::swift_call_fits_labels(r, decl, ctx))
    }

    fn finish(&self, found: ResolvedRef, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> ResolvedRef {
        crate::retarget_swift_overload(found, r, ctx)
    }

    fn receiver(&self, r: &UnresolvedRef, _: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef> {
        resolve_receiver::on_member(search, split_method_ref(&r.reference_name), false)
    }

    fn extension(&self, n: &shared_model::Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
        crate::is_swift_std_name_kept::is_swift_std_name_kept(n, r, ctx)
    }
    fn name_rules<'a>(&'a self, r: &'a UnresolvedRef, ctx: &'a dyn ResolutionContext, _fuzzy: bool) -> NameRules<'a> {
        let site = std::rc::Rc::new(resolve_swift_call_shape::SwiftCallSite::read(r, ctx));
        let filter = site.clone();
        NameRules {
            admits: Some(Box::new(move |n| filter.admits(n, ctx))),
            order: Some(Box::new(move |nodes| site.nearest(nodes))),
        }
    }
}

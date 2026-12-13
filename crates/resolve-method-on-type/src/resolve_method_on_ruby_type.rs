//! `resolve_method_on_ruby_type`: a Ruby type's method, else the one its class's ancestry answers.

use crate::methods_of::methods_of;
use crate::resolve_method_on_type::resolve_method_on_type;
use ::resolve_base::context::ResolutionContext;
use resolve_ruby_scope::{RubyMemo, ruby_instance_method_of};
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// The method `method_name` of the Ruby type `type_name` (fork `resolveMethodOnType`, name-matcher.ts:16366-16371,
/// :16490-16492): the type's own method as `resolve_method_on_type` answers it, an instance method before a class
/// method; with no method on the type, the instance method its class's real ancestry answers
/// (`ruby_instance_method_of`), read through `ruby`, the resolver's memo. A type with methods of the name that
/// `resolve_method_on_type` declines (a function value with several) gives none.
#[allow(clippy::too_many_arguments)]
pub fn resolve_method_on_ruby_type(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    ruby: &RubyMemo,
    confidence: f64,
    by: ResolvedBy,
) -> Option<ResolvedRef> {
    if let Some(found) = resolve_method_on_type(type_name, method_name, r, ctx, swift, confidence, by) {
        return Some(found);
    }
    if !methods_of(type_name, method_name, r, ctx).is_empty() {
        return None;
    }
    let inherited = ruby_instance_method_of(type_name, method_name, r, ctx, ruby)?;
    Some(ResolvedRef::new(r, &inherited.id, confidence, by))
}

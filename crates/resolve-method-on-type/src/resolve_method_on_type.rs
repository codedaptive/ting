//! `resolve_method_on_type`: a method of a known type, or of a type it extends or conforms to.

use crate::methods_of::methods_of;
use crate::rust_inherent_methods::rust_inherent_methods;
use crate::supertype_names::supertype_names;
use ::resolve_base::context::ResolutionContext;
use resolve_rank::prefer_call_site_file;
use resolve_ruby_scope::{RubyMethodKind, ruby_methods_of_kind_first};
use resolve_swift_paths::SwiftMemo;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::ReferenceKind;

/// How deep the walk through supertypes goes (the fork's `depth < 4`).
const MAX_SUPERTYPE_DEPTH: u32 = 4;

/// The method `method_name` of the type `type_name` (fork `resolveMethodOnType`): a method of the reference's language
/// family whose qualified name is `type_name::method_name` or ends `::type_name::method_name` (in-class or out-of-line).
/// With none, the method a supertype supplies, walked by name (`supertype_names`) four levels deep, so a Swift
/// protocol-extension member reaches a conforming type; the walk only finds a method that exists, so a wrong type
/// gives no edge. Rust narrows a mixed inherent/trait pool when at most one declared type has the name. Then among
/// several, the call site's own file first, then index order; a function value needs exactly one.
///
/// Ruby (name-matcher.ts:16366-16371, :16490-16492): with no method on the type there is no answer here and no
/// supertype walk by name, since a Ruby value's supertypes are its class's real ones: the ancestry step is
/// `resolve_method_on_ruby_type`'s, with the resolver's `RubyMemo`. Among several, an instance method (`def m`) comes
/// before a class method (`def self.m`) of the same order.
///
/// The fork's other ordering branches for Go packages, Kotlin extensions, Dart
/// extensions and C++ translation units come with those languages; its Java/Kotlin import-FQN
/// preference and `preferredFqn` argument are not ported (it says nothing for Swift); a TS/JS imported class's file is preferred by
/// `resolve_method_on_pinned_type`.
pub fn resolve_method_on_type(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    confidence: f64,
    by: ResolvedBy,
) -> Option<ResolvedRef> {
    on_type(type_name, method_name, r, ctx, swift, confidence, by, 0)
}

#[allow(clippy::too_many_arguments)]
fn on_type(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    confidence: f64,
    by: ResolvedBy,
    depth: u32,
) -> Option<ResolvedRef> {
    let ruby = r.language == Language::Ruby;
    let matches = methods_of(type_name, method_name, r, ctx);
    if matches.is_empty() {
        if ruby || depth >= MAX_SUPERTYPE_DEPTH {
            return None;
        }
        return supertype_names(type_name, r.language, ctx, swift)
            .iter()
            .find_map(|s| on_type(s, method_name, r, ctx, swift, confidence, by, depth + 1));
    }
    let matches = rust_inherent_methods(matches, type_name, r.language, ctx);
    if r.reference_kind == ReferenceKind::FunctionRef && matches.len() != 1 {
        return None;
    }
    let ordered = prefer_call_site_file(matches, &r.file_path);
    let chosen = ruby_methods_of_kind_first(ordered, ruby.then_some(RubyMethodKind::Instance))
        .into_iter()
        .next()?;
    Some(ResolvedRef::new(r, &chosen.id, confidence, by))
}

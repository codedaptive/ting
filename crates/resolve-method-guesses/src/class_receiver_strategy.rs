//! `class_receiver_strategy`: a call through a class named like its receiver.

use resolve_class_calls::class_strategy_method;
use resolve_class_calls::inherited_class_method;
use resolve_receiver_words::is_method_owner_kind;
use resolve_class_calls::reachable_classes;
use resolve_class_calls::ClassSearch;
use resolve_base_model::context::ResolutionContext;
use resolve_rank::prefer_call_site_file;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// Strategy 1 of the fork's `matchMethodCall` (name-matcher.ts:25106-25175): a receiver that names a class
/// (`Logger.log()`, `Logger::log()`) calls that class's method or one it inherits (`class_strategy_method`) on the
/// first class the call may mean (`reachable_classes`): 0.85, qualified-name. Else a method a supertype of any
/// same-language class of that name declares (0.8).
///
/// PHP (:25124-25127, :25165-25166, :25170): the classes the calling file can name (`php_file_names_class`) come
/// first, the rest after, each in its order; a class with no such method may be a Laravel facade, whose target's
/// method it takes (`php_facade_method`, 0.85); and nothing is taken from the classes' supertypes after the loop.
/// The fork reorders before its per-class filters, which `reachable_classes` applies here; a filter keeps the order,
/// so the result is the same.
///
/// C# (:25115-25119): the classes the call's namespaces can see come first (`csharp_visible_first`), both in the loop
/// and in the supertypes' fallback, which the fork draws from the same reordered list.
///
/// VB.NET (:25120-25122): the classes in the calling file come first, then those in its VB.NET project, then the rest
/// (`prefer_vb_project`), in the loop and in the supertypes' fallback alike.
///
/// Ruby (:25151-25153, :25170): a call on a class is a call of its class method (`Widget.build` reaches
/// `def self.build`, `class_strategy_method` with the `Class` kind), and nothing is taken from the classes'
/// supertypes after the loop.
///
/// Kotlin (:25155-25157): a method found on a class that the calling file cannot see (`is_kotlin_extension_in_scope`:
/// an extension beside the class, `fun Modes.shared()`, from another package with no import of its own) is skipped,
/// and the next class is tried. The fork's C++ rule (`cppMethodOf`) comes with C++.
pub fn class_receiver_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: &ClassSearch<'_>,
    resolver: &dyn resolve_language_api::LanguageResolver,
) -> Option<ResolvedRef> {
    let php = r.language == Language::Php;
    let ruby = r.language == Language::Ruby;
    let classes = resolver.classes(reachable_classes(receiver, r, ctx, search), receiver, r, ctx, false);
    for class in classes {
        let found = class_strategy_method(&class, method, ctx, resolver, true, search)
            .filter(|m| resolver.in_scope(m, r, ctx))
            .or_else(|| resolver.facade(&class, method, ctx));
        if let Some(found) = found {
            return Some(ResolvedRef::new(
                r,
                &found.id,
                0.85,
                ResolvedBy::QualifiedName,
            ));
        }
    }
    if php || ruby {
        return None;
    }
    let owners: Vec<Node> = ctx
        .get_nodes_by_name(receiver)
        .into_iter()
        .filter(|c| is_method_owner_kind(c) && c.language == r.language)
        .collect();
    let same_language = resolver.classes(prefer_call_site_file(owners, &r.file_path), receiver, r, ctx, false);
    let inherited = inherited_class_method(&same_language, method, ctx, search)?;
    Some(ResolvedRef::new(
        r,
        &inherited.id,
        0.8,
        ResolvedBy::QualifiedName,
    ))
}

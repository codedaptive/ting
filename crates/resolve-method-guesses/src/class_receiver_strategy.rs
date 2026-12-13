//! `class_receiver_strategy`: a call through a class named like its receiver.

use resolve_class_calls::class_strategy_method;
use resolve_class_calls::inherited_class_method;
use crate::is_kotlin_extension_in_scope::is_kotlin_extension_in_scope;
use resolve_receiver_words::is_method_owner_kind;
use resolve_class_calls::reachable_classes;
use resolve_csharp_visibility::csharp_visible_first;
use resolve_php::php_facade_method;
use resolve_php::php_file_names_class;
use resolve_ruby_scope::RubyMethodKind;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use resolve_rank::prefer_call_site_file;
use resolve_vbnet_source::prefer_vb_project;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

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
    exact: &ExactNameMemo,
) -> Option<ResolvedRef> {
    let php = r.language == Language::Php;
    let ruby = r.language == Language::Ruby;
    let mut classes = near_first(reachable_classes(receiver, r, ctx), receiver, r, ctx, exact);
    if php {
        let (named, rest): (Vec<Node>, Vec<Node>) =
            classes.into_iter().partition(|c| php_file_names_class(c, &r.file_path, ctx));
        classes = named.into_iter().chain(rest).collect();
    }
    for class in classes {
        let found = class_strategy_method(&class, method, ctx, &exact.ruby, ruby.then_some(RubyMethodKind::Class))
            .filter(|m| r.language != Language::Kotlin || is_kotlin_extension_in_scope(m, r, ctx, exact))
            .or_else(|| if php { php_facade_method(&class, method, ctx) } else { None });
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
    let same_language = near_first(prefer_call_site_file(owners, &r.file_path), receiver, r, ctx, exact);
    let inherited = inherited_class_method(&same_language, method, ctx)?;
    Some(ResolvedRef::new(
        r,
        &inherited.id,
        0.8,
        ResolvedBy::QualifiedName,
    ))
}

/// `classes` in the order the call's language reads them first: C#'s visible to the call's namespaces
/// (`csharp_visible_first`), VB.NET's in the calling file, then its project (`prefer_vb_project`); others as given.
fn near_first(
    classes: Vec<Node>,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    exact: &ExactNameMemo,
) -> Vec<Node> {
    match r.language {
        Language::Csharp => csharp_visible_first(classes, receiver, r, ctx, exact),
        Language::Vbnet => prefer_vb_project(classes, r, ctx),
        _ => classes,
    }
}

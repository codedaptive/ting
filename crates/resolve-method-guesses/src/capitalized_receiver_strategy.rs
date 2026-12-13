//! `capitalized_receiver_strategy`: a call on an instance named after its class.

use resolve_class_calls::class_strategy_method;
use resolve_class_calls::find_own_method;
use resolve_receiver_words::is_method_owner_kind;
use resolve_standard_methods::is_std_method_name;
use resolve_class_calls::reachable_classes;
use resolve_class_calls::ClassSearch;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;

/// Strategy 2 of the fork's `matchMethodCall` (name-matcher.ts:25242-25294): a receiver whose capitalized form names a
/// class (`permissionEngine` for `PermissionEngine`, `store` for `Store`) calls that class's method or one it inherits,
/// on the first class the call may mean (`reachable_classes`): 0.8, instance-method, a guess by name. `None` when
/// capitalizing changes nothing (the receiver already was a class name, which strategy 1 tried). PHP's order and
/// method lookup are `php_class_method`'s. A C# standard method name (`is_std_method_name`) is taken only as the
/// class's own method (`find_own_method`, :25276-25277): a `ToString` a class only inherits says nothing of a
/// receiver that shares a word with it. A Kotlin method the calling file cannot see (`is_kotlin_extension_in_scope`,
/// :25280) is skipped and the next class tried. Among several Ruby classes, the one Ruby's constant lookup finds for
/// the capitalized name where the call is written (`ruby_constant_qn` from `ruby_scope_at`, through the resolver's
/// `exact.ruby`) comes first, the rest in their order (:25254-25258); either of a Ruby class's two methods of the
/// name, `def self.m` or `def m`, is taken as declared first (:25268-25271).
pub fn capitalized_receiver_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    search: &ClassSearch<'_>,
    resolver: &dyn resolve_language_api::LanguageResolver,
) -> Option<ResolvedRef> {
    let mut chars = receiver.chars();
    let capitalized: String = chars.next()?.to_uppercase().chain(chars).collect();
    if capitalized == receiver {
        return None;
    }
    let classes = reachable_classes(&capitalized, r, ctx, search);
    let own_only = r.language == Language::Csharp && is_std_method_name(Language::Csharp, method);
    let found = if r.language == Language::Php {
        php_class_method(classes, &capitalized, method, r, ctx, resolver, search)
    } else {
        let classes = resolver.classes(classes, &capitalized, r, ctx, true);
        classes.iter().find_map(|class| {
            let reached = if own_only {
                find_own_method(class, method, ctx, resolver, false)
            } else {
                class_strategy_method(class, method, ctx, resolver, false, search)
            };
            reached.filter(|m| resolver.in_scope(m, r, ctx))
        })
    }?;
    let mut m = ResolvedRef::new(r, &found.id, 0.8, ResolvedBy::InstanceMethod);
    m.by_name = true;
    Some(m)
}

/// The PHP branch (:25252-25253, :25274-25275): the classes the calling file can name (`php_file_names_class`) first,
/// each through `class_strategy_method`; then the rest, each through `php_unnamed_class_method`, which takes an
/// inherited method only when the class is the one PHP class of its name among every method owner so named, counted
/// before the reachability and test-path filters, as the fork counts them.
fn php_class_method(
    classes: Vec<Node>,
    class_name: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    resolver: &dyn resolve_language_api::LanguageResolver,
    search: &ClassSearch<'_>,
) -> Option<Node> {
    let only_of_name = ctx
        .get_nodes_by_name(class_name)
        .iter()
        .filter(|c| is_method_owner_kind(c) && c.language == Language::Php)
        .count()
        == 1;
    resolver.classes(classes, class_name, r, ctx, true).iter().find_map(|class| {
        resolver.unnamed(class, method, only_of_name, r, ctx)
            .unwrap_or_else(|| class_strategy_method(class, method, ctx, resolver, false, search))
    })
}

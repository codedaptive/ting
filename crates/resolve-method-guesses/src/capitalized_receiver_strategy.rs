//! `capitalized_receiver_strategy`: a call on an instance named after its class.

use resolve_class_calls::class_strategy_method;
use resolve_class_calls::find_own_method;
use crate::is_kotlin_extension_in_scope::is_kotlin_extension_in_scope;
use resolve_receiver_words::is_method_owner_kind;
use resolve_standard_methods::is_std_method_name;
use resolve_class_calls::reachable_classes;
use resolve_php::php_file_names_class;
use resolve_php::php_unnamed_class_method;
use resolve_ruby_scope::{ruby_constant_qn, ruby_scope_at};
use resolve_name_memo::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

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
    exact: &ExactNameMemo,
) -> Option<ResolvedRef> {
    let mut chars = receiver.chars();
    let capitalized: String = chars.next()?.to_uppercase().chain(chars).collect();
    if capitalized == receiver {
        return None;
    }
    let mut classes = reachable_classes(&capitalized, r, ctx);
    if r.language == Language::Ruby && classes.len() > 1 {
        let looked = ruby_constant_qn(&capitalized, &ruby_scope_at(r, ctx, &exact.ruby), ctx);
        let (found, rest): (Vec<Node>, Vec<Node>) = classes.into_iter().partition(|c| c.qualified_name == looked);
        classes = found.into_iter().chain(rest).collect();
    }
    let own_only = r.language == Language::Csharp && is_std_method_name(Language::Csharp, method);
    let found = if r.language == Language::Php {
        php_class_method(classes, &capitalized, method, r, ctx, exact)
    } else {
        classes.iter().find_map(|class| {
            let reached = if own_only {
                find_own_method(class, method, ctx, None)
            } else {
                class_strategy_method(class, method, ctx, &exact.ruby, None)
            };
            reached.filter(|m| r.language != Language::Kotlin || is_kotlin_extension_in_scope(m, r, ctx, exact))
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
    exact: &ExactNameMemo,
) -> Option<Node> {
    let only_of_name = ctx
        .get_nodes_by_name(class_name)
        .iter()
        .filter(|c| is_method_owner_kind(c) && c.language == Language::Php)
        .count()
        == 1;
    let (named, rest): (Vec<Node>, Vec<Node>) =
        classes.into_iter().partition(|c| php_file_names_class(c, &r.file_path, ctx));
    named
        .iter()
        .find_map(|class| class_strategy_method(class, method, ctx, &exact.ruby, None))
        .or_else(|| {
            rest.iter()
                .find_map(|class| php_unnamed_class_method(class, method, only_of_name, ctx))
        })
}

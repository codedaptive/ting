//! `php_receiver_reaches`: whether a PHP receiver is named after a class that reaches a method.

use resolve_receiver_words::split_camel_case;
use crate::is_php_type_kind::is_php_type_kind;
use crate::php_ancestry::php_ancestry;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node};

/// Whether `receiver` is named after a PHP type whose ancestry holds `method`'s owner (fork `phpReceiverReaches`,
/// `name-matcher.ts:9226-9246`): the receiver's last `.` segment, its `$` dropped, and that name's last camel-case
/// word, each capitalized, are looked up by name. `$page->save()` reaches `Entity::save` through `Page`;
/// `$newRole->users()` reaches `Role`'s. False for a method with no `::` owner or an empty name.
pub fn php_receiver_reaches(receiver: &str, method: &Node, ctx: &dyn ResolutionContext) -> bool {
    let Some(cut) = method.qualified_name.rfind("::") else {
        return false;
    };
    let owner = &method.qualified_name[..cut];
    let segment = receiver.rsplit('.').next().unwrap_or(receiver);
    let last = segment.strip_prefix('$').unwrap_or(segment);
    if last.is_empty() {
        return false;
    }
    let word = split_camel_case(last).pop().unwrap_or_else(|| last.to_string());
    let mut names = vec![capitalized(last)];
    let second = capitalized(&word);
    if second != names[0] {
        names.push(second);
    }
    names.iter().any(|name| {
        ctx.get_nodes_by_name(name).iter().any(|decl| {
            decl.language == Language::Php
                && is_php_type_kind(decl.kind)
                && php_ancestry(std::slice::from_ref(&decl.qualified_name), ctx).qns.contains(owner)
        })
    })
}

/// `w` with its first character upper-cased (fork `charAt(0).toUpperCase() + slice(1)`).
fn capitalized(w: &str) -> String {
    let mut chars = w.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

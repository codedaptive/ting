//! `ruby_methods_of_caller_kind`: of a Ruby class's instance and class method of one name, the one a bare call means.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

/// Bit for a class method (`def self.x`) in the kinds a qualified name declares.
const CLASS: u8 = 1;
/// Bit for an instance method.
const INSTANCE: u8 = 2;

/// Of a Ruby class's two methods of one name, `def build` and `def self.build` (both `Widget::build`), the one a bare
/// call `r` means (fork `rubyMethodsOfCallerKind`, `name-matcher.ts:8888-8902`): a bare call is a call on `self`, so
/// in an instance method it is the instance method, and in a class method the class method. Only such pairs are
/// split: a candidate whose qualified name the candidates declare as both kinds is dropped when its kind is not the
/// caller's; every other candidate stays. A caller that is no Ruby method, or fewer than two candidates, splits
/// nothing.
pub fn ruby_methods_of_caller_kind(
    candidates: Vec<Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    if candidates.len() < 2 {
        return candidates;
    }
    let Some(caller) = ctx.get_node_by_id(&r.from_node_id) else {
        return candidates;
    };
    if caller.kind != NodeKind::Method || caller.language != Language::Ruby {
        return candidates;
    }
    let want_class = caller.is_static == Some(true);
    let is_ruby_method = |n: &Node| n.kind == NodeKind::Method && n.language == Language::Ruby;
    let mut kinds: HashMap<String, u8> = HashMap::new();
    for n in candidates.iter().filter(|n| is_ruby_method(n)) {
        *kinds.entry(n.qualified_name.clone()).or_default() |= if n.is_static == Some(true) { CLASS } else { INSTANCE };
    }
    let twin_of_other_kind = |n: &Node| {
        is_ruby_method(n)
            && kinds.get(n.qualified_name.as_str()) == Some(&(CLASS | INSTANCE))
            && (n.is_static == Some(true)) != want_class
    };
    candidates.into_iter().filter(|n| !twin_of_other_kind(n)).collect()
}

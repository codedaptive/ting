//! `ruby_ancestor_method`: the method the first of a Ruby class's ancestors declares.

use crate::ruby_ancestry::ruby_ancestry;
use crate::ruby_class_method_of::ruby_class_method_of;
use resolve_type_memo::RubyMemo;
use crate::ruby_method_kind::RubyMethodKind;
use crate::ruby_methods_of::ruby_methods_of;
use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// The method `name` the first of the Ruby class `qn`'s ancestors declares, past `qn` itself (fork
/// `rubyAncestorMethod`, `name-matcher.ts:9086-9098`), read through its real superclass and mixins (`ruby_ancestry`).
/// A class method (`kind` `Class`) is `ruby_class_method_of`'s. Otherwise an ancestor's instance method, or, when the
/// ancestor is a class, its first method of the name: a module's `def self.` stays the module's.
pub fn ruby_ancestor_method(
    qn: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    memo: &RubyMemo,
    kind: Option<RubyMethodKind>,
) -> Option<Node> {
    if kind == Some(RubyMethodKind::Class) {
        return ruby_class_method_of(qn, name, ctx, memo);
    }
    ruby_ancestry(qn, ctx, memo, false).iter().filter(|owner| *owner != qn).find_map(|owner| {
        let methods = ruby_methods_of(owner, name, ctx, memo);
        let is_class = || ctx.get_nodes_by_qualified_name(owner).iter().any(|d| d.kind == NodeKind::Class);
        match methods.iter().find(|n| n.is_static != Some(true)) {
            Some(instance) => Some(instance.clone()),
            None if is_class() => methods.into_iter().next(),
            None => None,
        }
    })
}

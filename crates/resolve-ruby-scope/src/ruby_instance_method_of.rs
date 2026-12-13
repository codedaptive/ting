//! `ruby_instance_method_of`: the instance method a value of a Ruby class answers from its ancestors.

use std::collections::HashSet;

use crate::is_ruby_namespace::is_ruby_namespace;
use crate::ruby_ancestry::ruby_ancestry;
use crate::ruby_constant_qn::ruby_constant_qn;
use resolve_type_memo::RubyMemo;
use crate::ruby_method_kind::RubyMethodKind;
use crate::ruby_methods_of::ruby_methods_of;
use crate::ruby_methods_of_kind_first::ruby_methods_of_kind_first;
use crate::ruby_scope_at::ruby_scope_at;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The instance method `name` a value of the Ruby class written `type_name` where `r` is answers from its ancestors
/// (fork `rubyInstanceMethodOf`, name-matcher.ts:8977-8996): the class Ruby's constant lookup finds there
/// (`ruby_constant_qn`), else, for a type read without its namespace, every Ruby class or module named like its last
/// segment, in index order; then each one's instance ancestry (`ruby_ancestry`), and of the first ancestor that
/// declares the name, its instance method before a class method.
pub fn ruby_instance_method_of(
    type_name: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &RubyMemo,
) -> Option<Node> {
    let looked = ruby_constant_qn(type_name, &ruby_scope_at(r, ctx, memo), ctx);
    let classes: Vec<String> = if ctx.get_nodes_by_qualified_name(&looked).iter().any(is_ruby_namespace) {
        vec![looked]
    } else {
        let simple = type_name.rsplit("::").next().unwrap_or(type_name);
        let mut seen = HashSet::new();
        ctx.get_nodes_by_name(simple)
            .into_iter()
            .filter(is_ruby_namespace)
            .map(|n| n.qualified_name)
            .filter(|qn| seen.insert(qn.clone()))
            .collect()
    };
    classes.iter().find_map(|qn| {
        ruby_ancestry(qn, ctx, memo, true).iter().find_map(|owner| {
            let methods = ruby_methods_of(owner, name, ctx, memo);
            ruby_methods_of_kind_first(methods, Some(RubyMethodKind::Instance)).into_iter().next()
        })
    })
}

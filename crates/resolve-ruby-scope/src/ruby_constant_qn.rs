//! `ruby_constant_qn`: the class or module a Ruby constant names where it is written.

use crate::is_ruby_namespace::is_ruby_namespace;
use resolve_base_model::context::ResolutionContext;

/// The class or module a constant `name` written inside `scope` names: the nearest enclosing namespace that declares
/// `<namespace>::<name>` as a Ruby class or module, else `name` itself (fork `rubyConstantQn`,
/// `name-matcher.ts:9101-9107`).
pub fn ruby_constant_qn(name: &str, scope: &str, ctx: &dyn ResolutionContext) -> String {
    let mut prefix = scope;
    loop {
        let qn = if prefix.is_empty() { name.to_string() } else { format!("{prefix}::{name}") };
        if prefix.is_empty() || ctx.get_nodes_by_qualified_name(&qn).iter().any(is_ruby_namespace) {
            return qn;
        }
        prefix = prefix.rfind("::").map_or("", |at| &prefix[..at]);
    }
}

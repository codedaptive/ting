//! `ruby_class_method_of`: the class method a Ruby class answers past its own.

use crate::is_ruby_namespace::is_ruby_namespace;
use crate::ruby_ancestry::ruby_ancestry;
use resolve_type_memo::RubyMemo;
use crate::ruby_methods_of::ruby_methods_of;
use crate::ruby_mixins_of::ruby_mixins_of;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The class method `name` the Ruby class `qn` answers past its own (fork `rubyClassMethodOf`,
/// `name-matcher.ts:9050-9078`). Up `qn` and its superclasses, each once: a superclass's own `def self.`, then for
/// each declaration of the class, an instance method of a module it `extend`s (or of that module's instance
/// ancestry), then one of the `ClassMethods` a module it `include`s brings along (ActiveSupport::Concern). Never an
/// instance method of an included module, nor a `def self.` of one. The next class up is the first superclass any
/// declaration writes.
pub(crate) fn ruby_class_method_of(qn: &str, name: &str, ctx: &dyn ResolutionContext, memo: &RubyMemo) -> Option<Node> {
    let named = |owner: &str, is_static: bool| {
        ruby_methods_of(owner, name, ctx, memo)
            .into_iter()
            .find(|n| (n.is_static == Some(true)) == is_static)
    };
    let mut seen: Vec<String> = Vec::new();
    let mut cls = Some(qn.to_string());
    while let Some(c) = cls.filter(|c| !seen.contains(c)) {
        let decls: Vec<Node> = ctx.get_nodes_by_qualified_name(&c).into_iter().filter(is_ruby_namespace).collect();
        if c != qn {
            if let Some(own) = named(&c, true) {
                return Some(own);
            }
        }
        for decl in &decls {
            let mixins = ruby_mixins_of(decl, ctx, memo);
            for module in &mixins.extended {
                let ancestry = ruby_ancestry(module, ctx, memo, true);
                if let Some(method) = ancestry.iter().find_map(|owner| named(owner, false)) {
                    return Some(method);
                }
            }
            for module in &mixins.included {
                let ancestry = ruby_ancestry(module, ctx, memo, true);
                let concern = ancestry.iter().find_map(|owner| named(&format!("{owner}::ClassMethods"), false));
                if concern.is_some() {
                    return concern;
                }
            }
        }
        cls = decls.iter().find_map(|decl| ruby_mixins_of(decl, ctx, memo).superclass.clone());
        seen.push(c);
    }
    None
}

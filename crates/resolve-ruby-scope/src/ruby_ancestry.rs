//! `ruby_ancestry`: a Ruby class's ancestors, in method lookup order.

use std::collections::HashSet;
use std::sync::Arc;

use crate::is_ruby_namespace::is_ruby_namespace;
use resolve_type_memo::RubyMemo;
use resolve_type_memo::RubyMixins;
use crate::ruby_mixins_of::ruby_mixins_of;
use resolve_base_model::context::ResolutionContext;

/// How many names one walk visits at most (fork `name-matcher.ts:8962`): a bound on a walk through a very wide or
/// cyclic hierarchy.
const MAX_VISITED: usize = 250;

/// A Ruby class's qualified name `qn`, those of its superclasses, and of every module mixed into any of them, in the
/// order Ruby looks a method up (fork `rubyAncestry`, `name-matcher.ts:8945-8975`): a name's prepended modules, the
/// name, its included modules, its extended ones unless `instance` (an instance does not answer a module its class
/// `extend`s), then its superclass, each walked the same way, every declaration of a name read (`ruby_mixins_of`). A
/// name is visited once, and no more than 250 names in all. Kept in `memo`.
pub(crate) fn ruby_ancestry(qn: &str, ctx: &dyn ResolutionContext, memo: &RubyMemo, instance: bool) -> Arc<[String]> {
    let key = (qn.to_string(), instance);
    if let Some(hit) = memo.ancestry.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return hit;
    }
    let mut walk = Walk { ctx, memo, instance, seen: HashSet::new(), order: Vec::new() };
    walk.visit(qn);
    let order: Arc<[String]> = walk.order.into();
    if let Ok(mut m) = memo.ancestry.lock() {
        m.insert(key, Arc::clone(&order));
    }
    order
}

struct Walk<'a> {
    ctx: &'a dyn ResolutionContext,
    memo: &'a RubyMemo,
    instance: bool,
    seen: HashSet<String>,
    order: Vec<String>,
}

impl Walk<'_> {
    fn visit(&mut self, q: &str) {
        if self.seen.contains(q) || self.seen.len() >= MAX_VISITED {
            return;
        }
        self.seen.insert(q.to_string());
        let mixins: Vec<Arc<RubyMixins>> = self
            .ctx
            .get_nodes_by_qualified_name(q)
            .iter()
            .filter(|decl| is_ruby_namespace(decl))
            .map(|decl| ruby_mixins_of(decl, self.ctx, self.memo))
            .collect();
        mixins.iter().flat_map(|m| &m.prepended).for_each(|p| self.visit(p));
        self.order.push(q.to_string());
        for m in &mixins {
            m.included.iter().for_each(|i| self.visit(i));
            if !self.instance {
                m.extended.iter().for_each(|e| self.visit(e));
            }
        }
        mixins.iter().filter_map(|m| m.superclass.as_deref()).for_each(|s| self.visit(s));
    }
}

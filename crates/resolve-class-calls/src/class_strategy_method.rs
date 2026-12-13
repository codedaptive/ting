//! `class_strategy_method`: the method a call through a class reaches on it.

use crate::find_own_method::find_own_method;
use crate::inherited_class_method::inherited_class_method;
use resolve_php::php_ancestor_method;
use resolve_ruby_scope::{RubyMemo, RubyMethodKind, ruby_ancestor_method};
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use ::shared::Node;

/// The class's own method `method_name` in its file (`find_own_method`), or else the nearest one a declared supertype
/// has (`inherited_class_method`), as a call on an instance of the class finds it (fork `classStrategyMethod`,
/// name-matcher.ts:31104-31110); for a PHP class the one its traits and ancestors reach (`php_ancestor_method`); for a
/// Ruby class the one its ancestors reach (`ruby_ancestor_method`, through the resolver's `ruby` memo). `kind`
/// picks between a Ruby class's two methods of the name, `def self.m` and `def m`, which share one qualified name:
/// those of the kind are looked at first (`find_own_method`), and a `Class` kind's inherited method is a class method.
pub fn class_strategy_method(
    class: &Node,
    method_name: &str,
    ctx: &dyn ResolutionContext,
    ruby: &RubyMemo,
    kind: Option<RubyMethodKind>,
) -> Option<Node> {
    find_own_method(class, method_name, ctx, kind).or_else(|| match class.language {
        Language::Ruby => ruby_ancestor_method(&class.qualified_name, method_name, ctx, ruby, kind),
        Language::Php => php_ancestor_method(class, method_name, ctx),
        _ => inherited_class_method(std::slice::from_ref(class), method_name, ctx),
    })
}

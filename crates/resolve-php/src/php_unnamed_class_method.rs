//! `php_unnamed_class_method`: the method a word-named PHP receiver reaches on a class the file cannot name.

use crate::php_ancestor_method::php_ancestor_method;
use crate::php_own_method::php_own_method;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The method `name` a variable named after PHP class `cls` reaches when the calling file cannot name that class
/// (fork `phpUnnamedClassMethod`, `name-matcher.ts:9384-9395`): the class's own, or what it inherits only when
/// `only_of_name` says it is the one class of that name. Drupal's `$theme->getName()` is the `Extension` the one
/// `Theme` extends.
pub fn php_unnamed_class_method(
    cls: &Node,
    name: &str,
    only_of_name: bool,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    php_own_method(cls, name, ctx).or_else(|| if only_of_name { php_ancestor_method(cls, name, ctx) } else { None })
}

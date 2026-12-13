//! `find_own_method`: a class's own method of a name, in its file.

use resolve_ruby_scope::{RubyMethodKind, ruby_methods_of_kind_first};
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;
use ::shared::NodeKind;

/// The method `method_name` of `class`'s file whose qualified name is the class's own (fork `findOwnMethod`,
/// name-matcher.ts:31087-31095): exactly `<class qualified name>::<method_name>`, else `<class name>::<method_name>`
/// alone or at the end (`Outer::Store::save` for a `Store` whose qualified name the index wrote differently). `kind`
/// picks between a Ruby class's two methods of the name, `def self.m` and `def m`, which share one qualified name:
/// those of the kind are looked at first (`ruby_methods_of_kind_first`); `None` keeps the file's order.
pub fn find_own_method(
    class: &Node,
    method_name: &str,
    ctx: &dyn ResolutionContext,
    kind: Option<RubyMethodKind>,
) -> Option<Node> {
    let methods: Vec<Node> = ctx
        .get_nodes_in_file(&class.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method && n.name == method_name)
        .collect();
    let methods = ruby_methods_of_kind_first(methods, kind);
    let exact = format!("{}::{method_name}", class.qualified_name);
    let by_name = format!("{}::{method_name}", class.name);
    let tail = format!("::{by_name}");
    methods
        .iter()
        .find(|n| n.qualified_name == exact)
        .or_else(|| methods.iter().find(|n| n.qualified_name == by_name || n.qualified_name.ends_with(&tail)))
        .cloned()
}

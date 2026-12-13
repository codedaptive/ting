//! `php_own_method`: a PHP type's own method of a name.

use resolve_base_model::context::ResolutionContext;
use shared_model::{Node, NodeKind};

/// The method `name` declared on `cls`, among the methods of that name in `cls`'s file: the one qualified
/// `<cls qn>::<name>` first, then one qualified `<cls name>::<name>` alone or at the end (fork `findOwnMethod` over
/// `fileMethodsNamed`, `name-matcher.ts:31087-31095` and `23206-23220`; the Ruby method-kind ordering never applies
/// to PHP). Never a substring test: `FileLogger::log` is not `Logger`'s.
pub(crate) fn php_own_method(cls: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let methods: Vec<Node> = ctx
        .get_nodes_in_file(&cls.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method && n.name == name)
        .collect();
    let exact = format!("{}::{name}", cls.qualified_name);
    let by_name = format!("{}::{name}", cls.name);
    let tail = format!("::{by_name}");
    methods
        .iter()
        .find(|n| n.qualified_name == exact)
        .or_else(|| methods.iter().find(|n| n.qualified_name == by_name || n.qualified_name.ends_with(&tail)))
        .cloned()
}

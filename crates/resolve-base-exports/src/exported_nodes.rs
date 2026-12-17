//! `exported_nodes`: the nodes a file exports.

use resolve_base_model::context::ResolutionContext;
use ::shared_model::Node;
use ::shared_model::NodeKind;

/// The file's nodes the extractor flagged `is_exported`, in index order. Python has no export keyword: every
/// module-level def is importable and the extractor flags none, so a file ending `.py` also gives its module-level
/// functions, classes, variables and constants, those whose qualified name holds no `::` (import-resolver.ts:296-300,
/// 607-608, 660 at 4fdda779). In a JS-family file only the file's own bindings (qualified name equal to the name) are
/// given: a flagged member of an object (`d::f`) is no export by its name; a local export clause naming it
/// (`exported_by_name`) or `exported_member` answers for it (import-resolver.ts:301-310 at 4fdda779).
pub fn exported_nodes(file: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let python = file.ends_with(".py");
    let js_family = is_js_family_file(file);
    let mut nodes = ctx.get_nodes_in_file(file);
    nodes.retain(|n| {
        (n.is_exported == Some(true) && !(js_family && n.qualified_name != n.name))
            || (python && is_python_module_level_def(n))
    });
    nodes
}

/// A def at module level: what `from mod import name` can bind.
fn is_python_module_level_def(n: &Node) -> bool {
    matches!(
        n.kind,
        NodeKind::Function | NodeKind::Class | NodeKind::Variable | NodeKind::Constant
    ) && !n.qualified_name.contains("::")
}

/// `nodes` with the module's own bindings (`qualified_name == name`) first, then the members of something else in the
/// file (`Box::one`), each group in input order; a file outside the JS family keeps `nodes` as given. A member can share
/// its name with a module binding, so the binding comes first; a member still answers when no binding has the name,
/// because `const { f } = d` gives `f` no node but `d::f` (fork `moduleBindingsFirst`, import-resolver.ts:323-327 at
/// 4fdda779).
pub fn module_bindings_first(file_path: &str, nodes: Vec<Node>) -> Vec<Node> {
    if !is_js_family_file(file_path) {
        return nodes;
    }
    let (mut own, members): (Vec<Node>, Vec<Node>) =
        nodes.into_iter().partition(|n| n.qualified_name == n.name);
    own.extend(members);
    own
}

/// The file's nodes named `name`, in `get_nodes_in_file` order.
pub fn nodes_in_file_named(file: &str, name: &str, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let mut nodes = ctx.get_nodes_in_file(file);
    nodes.retain(|n| n.name == name);
    nodes
}

/// Whether the path ends in a JavaScript or TypeScript source extension (fork `JS_FAMILY_FILE`, `\.(?:[cm]?[jt]sx?)$`).
pub fn is_js_family_file(path: &str) -> bool {
    let Some((_, ext)) = path.rsplit_once('.') else {
        return false;
    };
    let ext = ext.strip_prefix(['c', 'm']).unwrap_or(ext);
    matches!(ext, "js" | "ts" | "jsx" | "tsx")
}

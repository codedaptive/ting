//! The Python class a name refers to from a given file.

use resolve_base_model::context::ResolutionContext;
use resolve_base_python_text::is_python_word_char;
use resolve_base_model::types::ImportMapping;
use shared_model::{Language, Node, NodeKind};

use resolve_import_scope::import_mappings_of;
use resolve_python_classes::{PythonDefKind, python_class_named, python_module_class};
use resolve_python_module_scope::python_import_keys;

/// The class `name` refers to from `file_path` (fork `pythonRefClass`, name-matcher.ts:395-413), read against the
/// file's Python import mappings (`import a.b` maps local `b` to the namespace `a.b`). A name spelling a plainly
/// imported module and a word (`pkg.mod.Cls` after `import pkg.mod [as m]`) is the class `Cls` of that module, and
/// `None` when another mapping shares that module's local name (`import a.mod`, `import b.mod`; :397-404). Otherwise,
/// when a mapping binds the name's first segment, it is the class the import gives (:405-406); otherwise the one class
/// named `name` declared in `file_path` (:411-412). An imported class counts only when it is the one class of its
/// qualified name in its file (:407-409), and a name an import binds is never a class of the file's own.
///
/// Where the fork asks its import resolver for `<local>.Cls`, the module's class is read here by `python_module_class`.
/// For any other bound name, `python_class_named` (class kind) reads it from the import statements the way Python
/// binds them, so a name whose first segment only the fork's last-segment mapping binds (`mod.Cls` after
/// `import pkg.mod`, which binds `pkg` in Python) is `None` where the fork may find the class.
pub fn python_ref_class(name: &str, file_path: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    let imports = import_mappings_of(file_path, Language::Python, ctx);
    if let Some(module) = imports.iter().find(|m| spells_module_class(m, name)) {
        if imports.iter().filter(|i| i.local_name == module.local_name).count() != 1 {
            return None;
        }
        let class = &name[module.source.len() + 1..];
        let node = python_module_class(&module.source, class, file_path, ctx, PythonDefKind::Class)?;
        return one_of_its_name(node, ctx);
    }
    let first = name.split('.').next().unwrap_or(name);
    if imports.iter().any(|m| m.local_name == first) {
        // `python_class_named` falls back to the file's own class when no import statement binds the name.
        if python_import_keys(first, file_path, ctx).is_empty() {
            return None;
        }
        return one_of_its_name(python_class_named(name, file_path, ctx, PythonDefKind::Class)?, ctx);
    }
    let mut classes = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.file_path == file_path);
    let found = classes.next()?;
    classes.next().is_none().then_some(found)
}

/// Whether `name` is `<source>.<word>` for the namespace import `m` (fork :398-399, `\w` ASCII).
fn spells_module_class(m: &ImportMapping, name: &str) -> bool {
    m.is_namespace
        && name.strip_prefix(m.source.as_str()).and_then(|rest| rest.strip_prefix('.')).is_some_and(|rest| {
            !rest.is_empty() && rest.chars().all(is_python_word_char)
        })
}

/// `node` when it is the one class of its qualified name in its file (fork :408-409).
fn one_of_its_name(node: Node, ctx: &dyn ResolutionContext) -> Option<Node> {
    let same = ctx
        .get_nodes_by_qualified_name(&node.qualified_name)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Class && n.file_path == node.file_path)
        .count();
    (same == 1).then_some(node)
}

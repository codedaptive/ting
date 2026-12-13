//! The project class (or function) a Python type name means in a file.

use resolve_base_model::context::ResolutionContext;
use resolve_base_python::python_module_path;
use shared_model::Node;

use crate::python_def_node::python_def_node;
use crate::python_module_class::python_module_class;
use crate::python_unique::python_unique;
use crate::python_def_kind::PythonDefKind;
use resolve_python_module_scope::python_import_keys;

/// The project class `type_name` means in `from_file`, or with `PythonDefKind::Function` the module-level function
/// (fork `pythonClassNamed`, name-matcher.ts:28383-28423). When the file imports the name's first segment, each
/// import gives one candidate through `python_module_class`, and all must agree on one node: `from m import X [as
/// N]` gives `X` in `m` for a bare name and the module `m.X` (`m` + `X` when `m` is only dots) plus the middle
/// segments for a dotted one (`models.User`); a namespace import (`import m`, `import a.b as m`) gives nothing for a
/// bare name and the module `m` plus the middle segments for a dotted one (`m.User`, `pkg.models.User`). An import
/// of a module outside the project is `None`, never a same-named project class. With no import, a dotted name is
/// `None` and a bare one is the file's own unique declaration of that name and kind.
///
/// Tessera has no import mappings: the imports are the keys `module_scope::python_import_keys` reads for the first
/// segment (`source:exported` for a from-import, `module:*` for a namespace import), in place of the fork's
/// `context.getImportMappings`. So an import binds the local name Python gives it: `import pkg.models` binds `pkg`
/// (the fork's mapping names it `models`; `pythonImportsInScope`, import-resolver.ts:3649-3680). An import inside a
/// function counts, as the fork's mappings include it (name-matcher.ts:28209-28212). No memo.
pub fn python_class_named(
    type_name: &str,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    kind: PythonDefKind,
) -> Option<Node> {
    let segs: Vec<&str> = type_name.split('.').collect();
    let candidates: Vec<Option<Node>> = python_import_keys(segs[0], from_file, ctx)
        .iter()
        .map(|key| import_candidate(key, &segs, from_file, ctx, kind))
        .collect();
    if let Some(first) = candidates.first() {
        // Every binding of the name must agree on one class.
        let agree = candidates.iter().all(|c| c.as_ref().map(|n| &n.id) == first.as_ref().map(|n| &n.id));
        return first.clone().filter(|_| agree);
    }
    if segs.len() > 1 {
        return None;
    }
    let local = ctx.get_nodes_by_name(type_name).into_iter();
    python_unique(local.filter(|n| python_def_node(n, kind) && n.file_path == from_file))
}

/// The node one import key gives the name `segs` (fork name-matcher.ts:28394-28408): a bare name is `exported` in
/// the from-import's module (nothing for a namespace import); a dotted one is its last segment in the module the
/// import names (`python_module_path`: `m`, or `m.X` / `m` + `X` for a from-import) followed by the middle segments.
fn import_candidate(
    key: &str,
    segs: &[&str],
    from_file: &str,
    ctx: &dyn ResolutionContext,
    kind: PythonDefKind,
) -> Option<Node> {
    let (source, exported) = key.split_once(':').unwrap_or((key, ""));
    let namespace = exported == "*";
    if segs.len() == 1 {
        return (!namespace).then(|| python_module_class(source, exported, from_file, ctx, kind)).flatten();
    }
    let base = python_module_path(source, exported, namespace);
    let module = [&[base.as_str()], &segs[1..segs.len() - 1]].concat().join(".");
    python_module_class(&module, segs[segs.len() - 1], from_file, ctx, kind)
}

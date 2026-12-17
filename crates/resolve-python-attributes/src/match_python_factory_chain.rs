//! A Python call on what a factory or constructor call returns: `Handler().execute`, `make_client().send`.

use std::collections::BTreeSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_python_text::{is_python_word_char, python_enclosing_functions};
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};

use resolve_python_text::python_bound_in_def;
use resolve_python_classes::{PythonDefKind, python_class_named, python_lines, python_method_on_class};
use crate::python_factory_type::python_factory_type;
use resolve_python_methods::PythonTypeAnswer;
use resolve_python_builtins::is_python_built_in_dropped_call;

/// `callee().method` at `r` (fork `matchPythonFactoryChain`, name-matcher.ts:29135-29157), for a name
/// `^([A-Za-z_][A-Za-z0-9_.]*)\(\)\.([A-Za-z0-9_]+)$` in ASCII; any other name, or a call the fork's driver drops
/// as built-in (`is_python_built_in_dropped_call`, index.ts:1774-1777 and :3774-3818), gives `None`. A callee whose
/// first segment the innermost function around `r` binds (`python_bound_in_def`, its parameters included) is a
/// local, not the module's class or factory: `None`. A callee whose last segment is capitalised is the class it
/// names (`python_class_named`); any other is a factory, and only a project class it is typed to return
/// (`python_factory_type`) counts. The method on that class (`python_method_on_class`) is the edge: 0.85 for the
/// class's own, 0.8 for an inherited one. An edge read from files other than `r`'s carries them, sorted, as
/// `metadata.typeFrom` (a JSON array), as `match_python_attr_call` does.
pub fn match_python_factory_chain(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let (callee, method) = split_factory_chain(&r.reference_name)?;
    if is_python_built_in_dropped_call(r, ctx) {
        return None;
    }
    let head = callee.split('.').next().unwrap_or(callee);
    if let (Some(lines), Some(f)) = (python_lines(ctx, &r.file_path), python_enclosing_functions(r, ctx).first()) {
        if python_bound_in_def(&lines, f.start_line as usize, r.line as usize, head, true) {
            return None;
        }
    }
    let mut read = BTreeSet::new();
    let last = callee.rsplit('.').next().unwrap_or(callee);
    let class = if last.starts_with(|c: char| c.is_ascii_uppercase()) {
        python_class_named(callee, &r.file_path, ctx, PythonDefKind::Class)?
    } else {
        match python_factory_type(callee, false, &r.file_path, ctx, &mut read, 0) {
            PythonTypeAnswer::Class(n) => n,
            PythonTypeAnswer::Runtime | PythonTypeAnswer::Unknown => return None,
        }
    };
    let mut hit = python_method_on_class(&class, method, r, ctx, &mut read)?;
    read.remove(&r.file_path);
    if !read.is_empty() {
        let type_from = read.into_iter().map(serde_json::Value::String).collect();
        hit.metadata.get_or_insert_with(Default::default).insert("typeFrom".into(), serde_json::Value::Array(type_from));
    }
    Some(hit)
}

/// The callee and method of `callee().method`, both in the fork's ASCII classes: the callee a letter or `_` then
/// letters, digits, `_` and `.`; the method one or more letters, digits and `_`.
fn split_factory_chain(name: &str) -> Option<(&str, &str)> {
    let (callee, method) = name.split_once("().")?;
    let first = callee.chars().next()?;
    let callee_ok =
        (first.is_ascii_alphabetic() || first == '_') && callee.chars().all(|c| is_python_word_char(c) || c == '.');
    let method_ok = !method.is_empty() && method.chars().all(is_python_word_char);
    (callee_ok && method_ok).then_some((callee, method))
}

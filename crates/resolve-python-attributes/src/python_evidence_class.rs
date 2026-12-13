//! The class one piece of Python attribute evidence comes to.

use std::collections::BTreeSet;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use resolve_python_methods::{PythonTypeAnswer, python_agree};
use resolve_python_classes::{PythonDefKind, python_class_named};
use crate::python_factory_type::python_factory_type;
use crate::python_evidence::PythonEvidence;
use resolve_python_module_scope::is_python_outside_module_name;

/// The class `ev` comes to, read from `from_file` (fork `pythonEvidenceClass`, name-matcher.ts:28553-28575):
/// `Runtime` stays `Runtime`; `Arms` must agree (`python_agree`), both arms read; a named type is its project class
/// (`python_class_named`), else `Runtime` when its first segment is a module from outside the project
/// (`is_python_outside_module_name`) and the evidence is not class-level (Django's `author = ForeignKey(Author)`
/// hands instances an `Author`), else `Unknown`. A `cls(...)` factory is `cls_is`, the class a classmethod factory
/// is called on (`Unknown` when awaited or none); any other factory is `python_factory_type` at `depth`.
pub(crate) fn python_evidence_class(
    ev: &PythonEvidence,
    from_file: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
    depth: usize,
    cls_is: Option<&Node>,
) -> PythonTypeAnswer {
    match ev {
        PythonEvidence::Runtime => PythonTypeAnswer::Runtime,
        PythonEvidence::Arms(a, b) => {
            let a = python_evidence_class(a, from_file, ctx, read, depth, cls_is);
            let b = python_evidence_class(b, from_file, ctx, read, depth, cls_is);
            python_agree(&[a, b])
        }
        PythonEvidence::Type { name, class_level } => type_answer(name, *class_level, from_file, ctx),
        PythonEvidence::Factory { callee, awaited } if callee == "cls" => match cls_is {
            Some(cls) if !awaited => PythonTypeAnswer::Class(cls.clone()),
            _ => PythonTypeAnswer::Unknown,
        },
        PythonEvidence::Factory { callee, awaited } => {
            python_factory_type(callee, *awaited, from_file, ctx, read, depth)
        }
    }
}

/// A named type (fork name-matcher.ts:28565-28572): its project class, else `Runtime` for a type from outside the
/// project unless named in a class body, else `Unknown`.
fn type_answer(name: &str, class_level: bool, from_file: &str, ctx: &dyn ResolutionContext) -> PythonTypeAnswer {
    if let Some(cls) = python_class_named(name, from_file, ctx, PythonDefKind::Class) {
        return PythonTypeAnswer::Class(cls);
    }
    let head = name.split('.').next().unwrap_or(name);
    if !class_level && is_python_outside_module_name(head, from_file, ctx) {
        return PythonTypeAnswer::Runtime;
    }
    PythonTypeAnswer::Unknown
}

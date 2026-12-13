//! The types a Python module writes to its own global.

use resolve_base_model::context::ResolutionContext;
use resolve_base_python::module_scope::{python_global_bindings, PythonBinding};
use shared_model::Node;

use crate::python_constructor_call::python_constructor_call;
use resolve_python_module_scope::python_dynamic_global_write;
use crate::python_global_write::PythonGlobalWrite;

/// The types `global`'s own module writes to it (fork `pythonOwnGlobalWrites`, name-matcher.ts:1145-1165), or `None`
/// when a binding there leaves its type unknown, whatever other modules write. Unknown: a write through the module's
/// namespace dict (`python_dynamic_global_write`), any binding other than a plain assignment or annotation, a value
/// that is neither `None` nor one constructor call, or an annotation a constructor contradicts (`conn: A = B()`, last
/// names compared). An annotation is trusted over any other value (`conn: Base = make()`); `None` adds nothing.
pub(crate) fn python_own_global_writes(global: &Node, ctx: &dyn ResolutionContext) -> Option<Vec<PythonGlobalWrite>> {
    let file = &global.file_path;
    if python_dynamic_global_write(&global.name, file, ctx) {
        return None;
    }
    let mut writes = Vec::new();
    for binding in python_global_bindings(&global.name, file, ctx) {
        let PythonBinding::Assign { r#type, value, .. } = binding else {
            return None;
        };
        let constructor = (!value.is_empty() && value != "None")
            .then(|| python_constructor_call(&value))
            .flatten();
        let written = match (r#type, constructor) {
            (Some(annotated), Some(called)) if last_name(&annotated) != last_name(&called) => return None,
            (Some(annotated), _) => annotated,
            (None, _) if value == "None" => continue,
            (None, called) => called?,
        };
        writes.push(PythonGlobalWrite { r#type: written, file: file.clone() });
    }
    Some(writes)
}

fn last_name(dotted: &str) -> &str {
    dotted.rsplit('.').next().unwrap_or(dotted)
}

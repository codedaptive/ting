//! The project classes a Python class's own `class` line names as bases.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::python_class_base_names::python_class_base_names;
use crate::python_class_named::python_class_named;
use crate::python_def_kind::PythonDefKind;

/// Each base `python_class_base_names` reads off `cls`'s own `class` line, resolved from `cls`'s file by
/// `python_class_named`, `None` in its slot for one it cannot find (a base from outside the project) (fork
/// `pythonClassBases` and `pythonClassBasesUncached`, name-matcher.ts:28430-28439 and :28441-28443, without the
/// memo). Reading the header rather than `extends` edges keeps this answerable in the first pass.
pub fn python_class_bases(cls: &Node, ctx: &dyn ResolutionContext) -> Vec<Option<Node>> {
    python_class_base_names(cls, ctx)
        .iter()
        .map(|b| python_class_named(b, &cls.file_path, ctx, PythonDefKind::Class))
        .collect()
}

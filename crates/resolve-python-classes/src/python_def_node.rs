//! Whether a node is the kind of Python definition a lookup wants.

use shared_model::{Language, Node, NodeKind};

use crate::python_def_kind::PythonDefKind;

/// Whether `n` is a Python node of `kind`, and for `PythonDefKind::Function` a module-level one (qualified name equal
/// to its name) (the fork's filters in `pythonModuleClass` and `pythonClassNamed`, name-matcher.ts:28367-28368 and
/// :28420-28421).
pub(crate) fn python_def_node(n: &Node, kind: PythonDefKind) -> bool {
    let wanted = match kind {
        PythonDefKind::Class => NodeKind::Class,
        PythonDefKind::Function => NodeKind::Function,
    };
    n.kind == wanted && n.language == Language::Python && (kind == PythonDefKind::Class || n.qualified_name == n.name)
}

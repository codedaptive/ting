//! Whether a Python receiver names a module from outside the project.

use resolve_base_model::context::ResolutionContext;
use resolve_base_python::module_scope::python_binds_locally;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;

use crate::is_python_outside_module_name::is_python_outside_module_name;

/// Whether `name`, read at `r`, is a module the file imports from outside the project (`import subprocess`, `import
/// numpy as np`) and rebinds neither at module scope nor in the calling function (fork
/// `isPythonOutsideModuleReceiver`, name-matcher.ts:4951-4954): the file binds it only by such imports
/// (`is_python_outside_module_name`), and no function around `r` binds it other than by an import
/// (`python_binds_locally`). A call on it is that module's function, never a project method of the same name.
pub fn is_python_outside_module_receiver(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    r.language == Language::Python
        && is_python_outside_module_name(name, &r.file_path, ctx)
        && !python_binds_locally(name, r, ctx, false)
}

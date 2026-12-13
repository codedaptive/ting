//! The dotted module a Python import mapping names.

use super::python_module_path;
use resolve_base_model::types::ImportMapping;

/// The dotted module the Python import mapping `m` names (`python_module_path` of its source and exported name):
/// `import a.b [as m]` is `a.b`, `from . import mod` is `.mod`, `from pkg import mod as m` is `pkg.mod`. An exported
/// name `*` stands for the local name (fork import-resolver.ts:3741); the Python extractor gives a from-import no `*`
/// mapping (`from pkg import *` binds nothing), so only that site spells it out.
pub fn python_import_module_path(m: &ImportMapping) -> String {
    let name = if m.exported_name == "*" { &m.local_name } else { &m.exported_name };
    python_module_path(&m.source, name, m.is_namespace)
}

//! `PythonModuleIndex`: the indexed Python files and the roots modules are found from (import-resolver.ts:589-604).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;

/// What Python module lookup reads, built once per resolver run by `build_python_module_index`. Only indexed files
/// count: a module the index does not hold has no node to link to. Every set is ordered, so lookups iterate the same
/// way on every run.
#[derive(Debug, Default)]
pub struct PythonModuleIndex {
    /// Every indexed `*.py` file.
    pub(super) files: BTreeSet<String>,
    /// Directories holding an indexed `__init__.py`: regular packages.
    pub(super) package_dirs: BTreeSet<String>,
    /// Every directory holding a `.py` file at any depth, and the root `""`: namespace package candidates.
    pub(super) dirs: BTreeSet<String>,
    /// Roots that answer importers anywhere in the project; always holds `""`.
    pub(super) project_roots: BTreeSet<String>,
    /// Roots that answer only the importers inside their reach: root -> reach.
    pub(super) local_roots: BTreeMap<String, String>,
    /// Per top-level name, the roots providing it as (concrete, namespace); filled by `python_root_heads`.
    pub(super) heads: RefCell<HashMap<String, (Vec<String>, Vec<String>)>>,
}

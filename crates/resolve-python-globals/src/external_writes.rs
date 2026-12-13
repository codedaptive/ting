//! What other Python files write to a module global.

use std::collections::HashSet;

use crate::python_global_write::PythonGlobalWrite;

/// What files other than a module global's own write to it (fork `pythonExternalWrites`' result,
/// name-matcher.ts:1266).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ExternalWrites {
    /// Production writes that add a type: `<module>.<name> = Cls(…)` through an unambiguous import spelling of the
    /// global's module, each with the file that wrote it. Test files never add one.
    pub(crate) writes: Vec<PythonGlobalWrite>,
    /// A production write leaves the global's type unknown.
    pub(crate) unknown: bool,
    /// The test files (`conftest.py` included) that write it: they install doubles, so a reference in one of them
    /// resolves nothing through the global.
    pub(crate) writers: HashSet<String>,
}

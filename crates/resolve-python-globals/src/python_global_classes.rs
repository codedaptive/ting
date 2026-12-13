//! The classes a Python module global can hold.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use crate::python_external_writes::python_external_writes;
use crate::python_own_global_writes::python_own_global_writes;
use resolve_python_builtins::python_ref_class;

/// The classes module global `global` can hold, each once in write order (fork `pythonGlobalClasses`,
/// name-matcher.ts:1121-1138, without its memo): the types other files write to it, then those its own module writes
/// (`python_own_global_writes`), each resolved by `python_ref_class` in the file that wrote it. `None` when its own
/// module leaves the type unknown, another file's write does (`python_external_writes`), or a written type names no
/// one class there. The reference is the fork's (`{ ...ref, filePath: write.file }`); `python_ref_class` reads only
/// the file, so it is not read here. A written type the writing file imports is the class that import gives.
pub(crate) fn python_global_classes(
    global: &Node,
    _r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Vec<Node>> {
    let own = python_own_global_writes(global, ctx)?;
    let external = python_external_writes(global, ctx);
    if external.unknown {
        return None;
    }
    let mut seen = HashSet::new();
    let mut classes = Vec::new();
    for write in external.writes.iter().chain(&own) {
        let cls = python_ref_class(&write.r#type, &write.file, ctx)?;
        if seen.insert(cls.id.clone()) {
            classes.push(cls);
        }
    }
    Some(classes)
}

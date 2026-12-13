//! Whether every base in a Python class's hierarchy is known.

use std::collections::HashSet;

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::python_class_base_names::python_class_base_names;
use crate::python_class_bases::python_class_bases;
use resolve_python_module_scope::is_python_outside_module_name;

/// The classes one walk visits at most: past that, or at a class seen before, the hierarchy counts as known.
const MAX_CLASSES: usize = 5;

/// Whether every base in `cls`'s hierarchy is known (fork `pythonHierarchyKnown`, name-matcher.ts:28463-28471): each
/// base its `class` line names (`python_class_base_names`) is a project class (`python_class_bases`) whose own
/// hierarchy is known, or its first dotted segment is a module the file imports from outside the project
/// (`is_python_outside_module_name`). A base the reader cannot find may hold a method, so a class with one is no
/// evidence that a method is missing. At most five classes are visited, each once.
pub fn python_hierarchy_known(cls: &Node, ctx: &dyn ResolutionContext) -> bool {
    known(cls, ctx, &mut HashSet::new())
}

fn known(cls: &Node, ctx: &dyn ResolutionContext, seen: &mut HashSet<String>) -> bool {
    if seen.contains(&cls.id) || seen.len() >= MAX_CLASSES {
        return true;
    }
    seen.insert(cls.id.clone());
    let bases = python_class_bases(cls, ctx);
    python_class_base_names(cls, ctx)
        .iter()
        .enumerate()
        .all(|(i, name)| match bases.get(i).cloned().flatten() {
            Some(base) => known(&base, ctx, seen),
            None => is_python_outside_module_name(
                name.split('.').next().unwrap_or_default(),
                &cls.file_path,
                ctx,
            ),
        })
}

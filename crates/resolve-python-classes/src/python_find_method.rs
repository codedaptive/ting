//! A method on a Python class or one of the bases its `class` line names.

use std::collections::{BTreeSet, HashSet};

use resolve_base_model::context::ResolutionContext;
use shared_model::{Language, Node, NodeKind};

use crate::python_class_bases::python_class_bases;

/// The classes one search visits at most: a deeper or cyclic hierarchy is cut there.
const MAX_CLASSES: usize = 5;

/// `method` on `cls`, or on a base its own `class` line names (`python_class_bases`, depth first in order), with
/// whether it was inherited (fork `pythonFindMethod`, name-matcher.ts:28477-28499). A class's own method is a
/// Python method in its file whose qualified name is `<cls>::<method>` or ends `::<cls>::<method>`. Each class whose
/// bases are read adds its file to `read`. At most five classes are visited, each once.
pub fn python_find_method(
    cls: &Node,
    method: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
) -> Option<(Node, bool)> {
    find(cls, method, ctx, read, &mut HashSet::new())
}

fn find(
    cls: &Node,
    method: &str,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
    seen: &mut HashSet<String>,
) -> Option<(Node, bool)> {
    if seen.contains(&cls.id) || seen.len() >= MAX_CLASSES {
        return None;
    }
    seen.insert(cls.id.clone());
    let own_name = format!("{}::{method}", cls.name);
    let nested_name = format!("::{own_name}");
    let own = ctx.get_nodes_by_name(method).into_iter().find(|m| {
        m.kind == NodeKind::Method
            && m.language == Language::Python
            && m.file_path == cls.file_path
            && (m.qualified_name == own_name || m.qualified_name.ends_with(&nested_name))
    });
    if let Some(own) = own {
        return Some((own, false));
    }
    read.insert(cls.file_path.clone());
    python_class_bases(cls, ctx)
        .iter()
        .flatten()
        .find_map(|base| find(base, method, ctx, read, seen))
        .map(|(m, _)| (m, true))
}

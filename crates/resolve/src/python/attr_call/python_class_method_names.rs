use std::collections::{BTreeSet, HashSet};

use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node, NodeKind};

use super::{python_class_bases, MAX_CLASSES};

pub(crate) fn python_class_method_names(cls: &Node, ctx: &dyn ResolutionContext) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut seen = HashSet::new();
    let mut pending = vec![cls.clone()];
    while let Some(class) = pending.pop() {
        if seen.len() == MAX_CLASSES {
            break;
        }
        if !seen.insert(class.id.clone()) {
            continue;
        }
        for node in ctx.get_nodes_in_file(&class.file_path) {
            if node.language != Language::Python || node.kind != NodeKind::Method {
                continue;
            }
            let mut parts = node.qualified_name.rsplit("::");
            if parts.next() == Some(node.name.as_str()) && parts.next() == Some(class.name.as_str()) {
                names.insert(node.name);
            }
        }
        pending.extend(python_class_bases(&class, ctx).into_iter().rev().flatten());
    }
    names
}

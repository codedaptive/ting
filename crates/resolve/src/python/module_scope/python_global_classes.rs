use std::collections::{BTreeSet, HashSet};

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

use super::{python_external_writes, python_own_global_writes};
use crate::python::class_members::python_ref_class;

pub(crate) fn python_global_classes(
    global: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<(Vec<Node>, Vec<String>)> {
    let own = python_own_global_writes(global, ctx)?;
    let external = python_external_writes(global, ctx);
    if external.unknown || external.writers.contains(&r.file_path) {
        return None;
    }
    let mut seen = HashSet::new();
    let mut classes = Vec::new();
    let mut files = BTreeSet::new();
    for write in external.writes.into_iter().chain(own) {
        let cls = python_ref_class(&write.r#type, &write.file, ctx)?;
        files.insert(write.file);
        if seen.insert(cls.id.clone()) {
            classes.push(cls);
        }
    }
    Some((classes, files.into_iter().collect()))
}

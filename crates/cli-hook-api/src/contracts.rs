//! Shared checks for workspace discovery, opening an index and using it.

use super::{FrontloadProbes, HookEngine, HookIndex};
use std::path::Path;

/// The workspace has one indexed child and an absent sibling.
pub fn probes(probes: &dyn FrontloadProbes, workspace: &Path) {
    let child = workspace.join("api");
    assert!(probes.looks_like_project_root(workspace));
    assert!(!probes.looks_like_project_root(&workspace.join("missing")));
    assert!(!probes.is_initialized(workspace));
    assert!(probes.is_initialized(&child));
    assert_eq!(probes.find_indexed_subproject_roots(workspace), [child.clone()]);
    assert!(probes.find_indexed_subproject_roots(&child).is_empty());
}

/// Only the registered root opens and the idle project has no rebuild.
pub fn engine<M>(engine: &dyn HookEngine<M>, root: &Path) {
    assert!(!engine.rebuild_in_progress(root));
    assert!(engine.open(&root.join("unknown")).is_none());
    let index = engine.open(root).expect("registered project");
    assert!(!index.has_symbol("missing"));
    index.close();
}

/// Check exact symbol lookup, live segment matches, exploration and release of the caller’s share.
pub fn index<M>(
    index: Box<dyn HookIndex<M>>,
    root: &Path,
    fields: impl Fn(&M) -> (&str, &str),
    released: impl FnOnce() -> bool,
) {
    assert!(index.has_symbol("OrderStateMachine"));
    assert!(!index.has_symbol("OrderState"));
    assert!(index.segment_vocab_usable());
    let rows = index.segment_matches(&["state".into(), "machine".into()]);
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().all(|row| {
        let (name, path) = fields(row);
        name.contains("StateMachine") && path == "orders.ts"
    }));
    assert!(index.segment_matches(&["unknown".into(), "missing".into()]).is_empty());
    let answer = index.explore("OrderStateMachine", root);
    assert!(!answer.is_error && answer.text.contains("OrderStateMachine"), "{answer:?}");
    index.close();
    assert!(released());
}

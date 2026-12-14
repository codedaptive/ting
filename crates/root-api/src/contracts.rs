use crate::RootProbe;
use std::path::Path;

/// A normal checkout has a named index, a linked worktree and an independent nested repository.
pub fn roots(probe: &dyn RootProbe, root: &Path, linked: &Path, nested: &Path, plain: &Path) {
    let tail = root.join("src/missing");
    assert_eq!(probe.canonical(&tail), tail);
    assert_eq!(probe.marker_root(&tail).as_deref(), Some(root));
    assert_eq!(probe.worktree(&tail).as_deref(), Some(root));
    let store = probe.common_dir(&tail).unwrap();
    assert_eq!(probe.common_dir(linked), Some(store.clone()));
    assert_eq!(probe.worktree(linked).as_deref(), Some(linked));
    assert!(probe.not_nested(linked, root));
    assert_ne!(probe.common_dir(nested).unwrap(), store);
    assert!(!probe.not_nested(nested, root));
    assert_eq!(probe.worktree(plain), None);
    assert_eq!(probe.marker_root(plain), None);
    assert_eq!(probe.common_dir(plain), None);
    assert!(!probe.not_nested(plain, root));
    assert!(probe.initialized(root, Some(".custom")));
    assert!(!probe.initialized(root, None));
    assert!(!probe.initialized(&tail, Some(".custom")));
}

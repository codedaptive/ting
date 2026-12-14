use root_api::RootProbe;
use root_memory::MemoryRoots;
use std::path::Path;

#[test]
fn observations() {
    let root = Path::new("/repo");
    let linked = root.join("linked");
    let nested = root.join("nested");
    let mut tree = MemoryRoots::default();
    for path in [root, &linked] {
        tree.checkouts.insert(path.into(), Some(root.join(".git")));
    }
    tree.checkouts.insert(nested.clone(), Some(nested.join(".git")));
    tree.indexes.insert((root.into(), Some(".custom".into())));
    root_api::contracts::roots(&tree, root, &linked, &nested, Path::new("/outside"));
    tree.aliases.insert("/alias".into(), root.into());
    assert_eq!(tree.canonical(Path::new("/alias/src/missing")), root.join("src/missing"));
    assert!(tree.initialized(Path::new("/alias"), Some(".custom")));
    assert_eq!(tree.worktree(Path::new("/alias/src")), Some(root.into()));
    tree.checkouts.insert(nested.clone(), None);
    assert!(tree.marker_root(&nested).is_some());
    assert!(tree.common_dir(&nested).is_none());
    assert!(tree.worktree(&nested).is_none());
    assert!(!tree.not_nested(&nested, root));
}

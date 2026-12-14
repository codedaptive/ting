use project_roots::{nearest_index_root, nearest_index_root_in, select_index_root_for_call,
    select_index_root_for_call_in, server_data_folder};
use root_memory::MemoryRoots;
use std::path::Path;

#[test]
fn folders_and_missing_tails() {
    let root = Path::new("/parent");
    let child = root.join("nested");
    let tail = child.join("src/missing");
    let mut tree = MemoryRoots::default();
    assert_eq!(nearest_index_root(&tree, &tail), None);
    let folder = server_data_folder();
    let other = if folder.as_deref() == Some("named") { "alternate" } else { "named" };
    tree.indexes.insert((root.into(), folder.clone()));
    tree.indexes.insert((child.clone(), Some(other.into())));
    assert_eq!(nearest_index_root(&tree, &tail), Some(root.into()));
    assert_eq!(nearest_index_root_in(&tree, &child, Some(other)), Some(child.clone()));
    assert_eq!(select_index_root_for_call(&tree, &tail, true), Some(root.into()));
    tree.checkouts.insert(root.into(), Some(root.join(".git")));
    for builder in [true, false] {
        assert_eq!(select_index_root_for_call_in(&tree, &tail, builder, Some(other)), None);
        tree.indexes.insert((root.into(), Some(other.into())));
        assert_eq!(select_index_root_for_call_in(&tree, &tail, builder, Some(other)), Some(root.into()));
        tree.indexes.remove(&(root.into(), Some(other.into())));
    }
}

#[test]
fn builder_requires_a_confirmed_shared_repository() {
    let root = Path::new("/work");
    let nested = root.join("nested");
    let mut tree = MemoryRoots::default();
    tree.indexes.insert((root.into(), None));
    tree.checkouts.insert(root.into(), Some(root.join(".git")));
    tree.aliases.insert("/link".into(), nested.clone());
    let path = Path::new("/link/new/file");
    assert_eq!(nearest_index_root_in(&tree, path, None), None);
    for (common, accepted) in [(None, false), (Some(nested.join(".git")), false), (Some(root.join(".git")), true)] {
        tree.checkouts.insert(nested.clone(), common);
        assert_eq!(select_index_root_for_call_in(&tree, path, false, None), Some(root.into()));
        assert_eq!(select_index_root_for_call_in(&tree, path, true, None), accepted.then(|| root.into()));
    }
}

use std::sync::Arc;

use watcher_scope::EventFilter;
use watcher_scope::walk_watch_tree;
use ::shared_model::ScanConfig;
use shared::test_support::TempDir;

#[test]
fn every_folder_in_scope_and_never_an_ignored_one() {
    let root = &TempDir::new("walk-tree").path;
    for dir in ["src/a", "src/b", "node_modules/x", ".git/objects", "gen"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    let filter = EventFilter::build(root, Arc::new(ScanConfig::default));
    let tree = walk_watch_tree(root, &filter, false);
    let desired: Vec<_> = tree.desired.iter().map(|(d, _)| d.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")).collect();
    assert_eq!(desired, ["", "src", "src/a", "src/b"]);
    assert_eq!(tree.dirs.len(), 4);
    // With a recursive root stream nothing unlinked needs a watch of its own.
    assert!(walk_watch_tree(root, &filter, true).desired.is_empty());
}

#[cfg(unix)]
#[test]
fn follows_folder_links_once_per_real_folder() {
    let base = &TempDir::new("walk-links").path;
    let root = base.join("root");
    let outside = base.join("outside");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(outside.join("inner")).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("ext")).unwrap();
    std::os::unix::fs::symlink(&root, outside.join("back")).unwrap();
    std::os::unix::fs::symlink(root.join("src"), root.join("alias")).unwrap();
    let filter = EventFilter::build(&root, Arc::new(ScanConfig::default));
    let tree = walk_watch_tree(&root, &filter, true);
    let linked: Vec<_> = tree.desired.iter().map(|(d, r)| (d.clone(), r.clone())).collect();
    // `alias` sorts first and claims src's real folder; `ext` leads outside; `back` cycles to the root, seen already.
    assert_eq!(linked, vec![(root.join("alias"), root.join("src")), (root.join("ext"), outside.clone())]);
    assert_eq!(tree.dirs.get(&root.join("ext/inner")), Some(&outside.join("inner")));
}

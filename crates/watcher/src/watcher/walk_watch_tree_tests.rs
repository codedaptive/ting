// codechi:test rit
use std::sync::Arc;

use super::event_filter::EventFilter;
use super::walk_watch_tree::walk_watch_tree;
use ::source_files::ScanConfig;
use ::repo_state::git::temp_dir;

#[test]
fn every_folder_in_scope_and_never_an_ignored_one() {
    let root = temp_dir("walk-tree");
    for dir in ["src/a", "src/b", "node_modules/x", ".git/objects", "gen"] {
        std::fs::create_dir_all(root.join(dir)).unwrap();
    }
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    let filter = EventFilter::build(&root, Arc::new(ScanConfig::default));
    let tree = walk_watch_tree(&root, &filter, false);
    let desired: Vec<_> = tree.desired.iter().map(|(d, _)| d.strip_prefix(&root).unwrap().display().to_string()).collect();
    assert_eq!(desired, ["", "src", "src/a", "src/b"]);
    assert_eq!(tree.dirs.len(), 4);
    // With a recursive root stream nothing unlinked needs a watch of its own.
    assert!(walk_watch_tree(&root, &filter, true).desired.is_empty());
}

#[cfg(unix)]
#[test]
fn a_linked_root_keeps_logical_keys_and_real_folder_values() {
    let base = temp_dir("walk-linked-root");
    let real = base.join("real");
    let link = base.join("link");
    std::fs::create_dir_all(real.join("src")).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let filter = EventFilter::build(&link, Arc::new(ScanConfig::default));
    let tree = walk_watch_tree(&link, &filter, false);
    assert_eq!(tree.dirs[&link], real);
    assert_eq!(tree.dirs[&link.join("src")], real.join("src"));
    assert_eq!(tree.desired, [(link.clone(), real.clone()), (link.join("src"), real.join("src"))]);
}

#[cfg(unix)]
#[test]
fn follows_folder_links_once_per_real_folder() {
    let base = temp_dir("walk-links");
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

use project_roots::index_root_admission;
use root_api::RepoAnchor;

#[test]
fn index_boundary() {
    let root = std::env::current_dir().unwrap();
    let anchor = RepoAnchor {
        launch_dir: root.clone(),
        root: root.clone(),
        common_dir: None,
    };
    assert_eq!(index_root_admission(&root_memory::MemoryRoots::default(), &anchor, &root), None);
    let outside = anchor.root.parent().unwrap();
    let reason = index_root_admission(&root_memory::MemoryRoots::default(), &anchor, outside).unwrap();
    assert!(reason.contains(&anchor.root.display().to_string()));
    assert!(reason.contains(&outside.display().to_string()));
}

#[test]
fn session_boundary() {
    use project_roots::{resolve_repo_anchor, session_call_guard, MISSING_PROJECT_PATH_TEXT};
    use root_memory::MemoryRoots;
    use serde_json::json;

    let root = std::env::current_dir().unwrap().canonicalize().unwrap();
    let child = root.join("src");
    let mut tree = MemoryRoots::default();
    let plain = resolve_repo_anchor(&tree, &root);
    assert_eq!(plain.root, root);
    let check = |tree: &MemoryRoots, anchor: Option<&RepoAnchor>, value| {
        session_call_guard(tree, json!({"projectPath": value}).as_object().unwrap(), anchor)
    };
    assert_eq!(session_call_guard(&tree, &Default::default(), None).unwrap_err(), MISSING_PROJECT_PATH_TEXT);
    for value in [json!(null), json!(" "), json!(4)] {
        assert_eq!(check(&tree, None, value).unwrap_err(), MISSING_PROJECT_PATH_TEXT);
    }
    assert!(check(&tree, None, json!("src")).unwrap_err().contains("Restart"));
    assert_eq!(check(&tree, Some(&plain), json!("src")), Ok(child.clone()));
    tree.aliases.insert(child.clone(), root.parent().unwrap().into());
    assert!(check(&tree, Some(&plain), json!("src/missing")).is_err());
    tree.aliases.clear();
    let linked = root.with_file_name("linked");
    for dir in [&root, &linked] {
        tree.checkouts.insert(dir.clone(), Some(root.join(".git")));
    }
    let anchor = resolve_repo_anchor(&tree, &child);
    assert_eq!(anchor.root, root);
    assert_eq!(check(&tree, Some(&anchor), json!("new")), Ok(child.join("new")));
    assert!(index_root_admission(&tree, &anchor, &linked).is_none());
    tree.checkouts.insert(child.clone(), Some(child.join(".git")));
    assert!(index_root_admission(&tree, &anchor, &child).is_some());
}

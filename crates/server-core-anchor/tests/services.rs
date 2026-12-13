use server_core_anchor::anchor::index_root_admission;
use tool_protocol::RepoAnchor;

#[test]
fn index_boundary() {
    let root = std::env::current_dir().unwrap();
    let anchor = RepoAnchor {
        launch_dir: root.clone(),
        root: root.clone(),
        common_dir: None,
    };
    assert_eq!(index_root_admission(&anchor, &root), None);
    let outside = anchor.root.parent().unwrap();
    let reason = index_root_admission(&anchor, outside).unwrap();
    assert!(reason.contains(&anchor.root.display().to_string()));
    assert!(reason.contains(&outside.display().to_string()));
}

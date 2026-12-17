// codechi:test rit
use super::Session;
use ::server_core::protocol::ToolRegistry;
use ::server_core::anchor::RepoAnchor;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn keeps_the_anchor_and_the_focus_as_session_entries() {
    let anchor = RepoAnchor {
        launch_dir: "/r".into(),
        root: "/r".into(),
        common_dir: None,
    };
    let session = Session::new(
        Some(anchor.clone()),
        &strings(&["src/", "lib", "src"]),
        ToolRegistry::new(),
    );
    assert_eq!(session.anchor, Some(anchor));
    assert_eq!(session.focus, strings(&["src", "lib"]));
}

#[test]
fn a_whole_repository_entry_is_no_focus() {
    let session = Session::new(None, &strings(&["src", "."]), ToolRegistry::new());
    assert!(session.focus.is_empty());
    assert_eq!(session.anchor, None);
}

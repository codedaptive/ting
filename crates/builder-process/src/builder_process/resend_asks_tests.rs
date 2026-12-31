// codechi:test zit
use std::time::Duration;

use super::build_ask::BuildAsk;
use super::client_state::ClientState;
use super::resend_asks::resend_asks;

fn ask(path: &str, anchor: Option<&str>, folder: Option<&str>) -> BuildAsk {
    BuildAsk { project_path: path.into(), anchor_root: anchor.map(str::to_string), folder: folder.map(str::to_string) }
}

fn key(root: &str, folder: Option<&str>) -> (String, Option<String>) {
    (root.into(), folder.map(str::to_string))
}

// Every held root is asked for in each folder it is held in, and each build with its folder (SPEC rule 39).
#[test]
fn held_roots_then_builds_with_their_anchors_and_the_builds_are_forgotten() {
    let mut state = ClientState::new(Duration::from_millis(200));
    state.held.insert(key("/x/b", None), key("/x/b", None));
    state.held.insert(key("/x/a", Some("cg-alt")), key("/x/a", Some("cg-alt")));
    state.held.insert(key("/x/a", None), key("/x/a", None));
    state.building.push((key("/x/p", None), ask("/x/p/src", Some("/x/p"), None)));
    state.building.push((key("/x/w", Some("cg-alt")), ask("/x/w", None, Some("cg-alt"))));
    let asks = resend_asks(&mut state);
    let expected = vec![
        ask("/x/a", None, None),
        ask("/x/a", None, Some("cg-alt")),
        ask("/x/b", None, None),
        ask("/x/p/src", Some("/x/p"), None),
        ask("/x/w", None, Some("cg-alt")),
    ];
    assert_eq!(asks, expected);
    assert!(state.building.is_empty());
    assert_eq!(state.held.len(), 3, "held roots stay held");
}

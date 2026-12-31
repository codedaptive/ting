use super::path_state::PathState;
use crate::database::test_store::file;

#[test]
fn content_hidden_distinguishes_stat_from_held_paths() {
    let base = file("a.ts", "same");
    for (hash, tombstoned, has_nodes, held, shadowed, hidden) in [
        (None, false, true, Some(&base), false, false),
        (None, true, false, Some(&base), true, true),
        (Some("same"), true, false, Some(&base), true, true),
        (Some("same"), false, false, Some(&base), true, false),
        (Some("same"), false, true, Some(&base), true, true),
        (Some("other"), false, false, Some(&base), true, true),
        (Some("same"), false, false, None, true, true),
    ] {
        let state = PathState { record: hash.map(|h| file("a.ts", h)), tombstoned, has_nodes };
        assert_eq!((state.shadowed(), state.content_hidden(held)), (shadowed, hidden), "{hash:?} {tombstoned} {has_nodes}");
    }
}

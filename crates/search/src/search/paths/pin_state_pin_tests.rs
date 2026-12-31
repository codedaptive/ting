// codechi:test zit
//! `PinState::pin`: consuming a token and pinning its files.

use super::pin_state_fixture::{paths, pin_state};
use crate::search::paths::QueryLineAnchor;

#[test]
fn one_file_is_pinned_remembered_and_anchored() {
    let indexed = paths(&["src/a.ts"]);
    let mut state = pin_state("see src/a.ts:12", &indexed);
    state.pin(1, &indexed, Some((12, 12)));
    assert!(state.consumed.contains(&1));
    assert_eq!(state.pinned, ["src/a.ts"]);
    assert_eq!(state.single_file_at, [(1, "src/a.ts".to_string())]);
    assert_eq!(
        state.anchors,
        [QueryLineAnchor {
            file: "src/a.ts".into(),
            start: 12,
            end: 12
        }]
    );
}

#[test]
fn several_files_are_pinned_once_each_with_no_anchor() {
    let indexed = paths(&["a/x.ts", "b/x.ts"]);
    let mut state = pin_state("x.ts x.ts", &indexed);
    state.pin(0, &indexed, Some((1, 2)));
    state.pin(1, &indexed, None);
    assert_eq!(state.pinned, ["a/x.ts", "b/x.ts"]);
    assert!(state.single_file_at.is_empty());
    assert!(state.anchors.is_empty());
}

#[test]
fn the_pin_budget_stops_pinning_but_the_token_is_still_consumed() {
    let indexed = paths(&["a.ts", "b.ts"]);
    let mut state = pin_state("a.ts b.ts", &indexed);
    state.max_pins = 1;
    state.pin(0, &indexed[..1], None);
    state.pin(1, &indexed[1..], Some((3, 4)));
    assert_eq!(state.pinned, ["a.ts"]);
    assert!(state.consumed.contains(&1));
    // `b.ts` was not pinned, so it is neither remembered nor anchored.
    assert_eq!(state.single_file_at, [(0, "a.ts".to_string())]);
    assert!(state.anchors.is_empty());
}

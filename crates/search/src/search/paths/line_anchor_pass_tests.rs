// codechi:test zit
//! `line_anchor_pass`: prose line ranges bound to the nearest single-file token.

use super::line_anchor_pass::line_anchor_pass;
use super::pin_state::PinState;
use super::pin_state_fixture::{paths, pin_state};
use crate::search::paths::QueryLineAnchor;

fn anchor(file: &str, start: u32, end: u32) -> QueryLineAnchor {
    QueryLineAnchor {
        file: file.into(),
        start,
        end,
    }
}

/// Token `at` pinned `file` alone, as the first two passes record it.
fn pinned_at(state: &mut PinState, at: usize, file: &str) {
    state.consumed.insert(at);
    state.single_file_at.push((at, file.to_string()));
}

#[test]
fn nothing_happens_without_a_single_file_token() {
    let indexed = paths(&[]);
    let mut state = pin_state("lines 1-2", &indexed);
    line_anchor_pass(&mut state);
    assert!(state.anchors.is_empty() && state.consumed.is_empty());
}

#[test]
fn a_range_after_a_line_word_binds_and_takes_the_word_too() {
    let indexed = paths(&[]);
    let mut state = pin_state("a.ts see lines 900-1003, please", &indexed);
    pinned_at(&mut state, 0, "a.ts");
    line_anchor_pass(&mut state);
    assert_eq!(state.anchors, [anchor("a.ts", 900, 1003)]);
    assert!(state.consumed.contains(&2) && state.consumed.contains(&3));
    assert!(!state.consumed.contains(&4));
}

#[test]
fn a_to_range_an_l_form_and_a_number_right_after_the_path_bind() {
    let indexed = paths(&[]);
    let mut state = pin_state("a.ts 42 line 7 to 9 L88-L120", &indexed);
    pinned_at(&mut state, 0, "a.ts");
    line_anchor_pass(&mut state);
    assert_eq!(
        state.anchors,
        [
            anchor("a.ts", 42, 42),
            anchor("a.ts", 7, 9),
            anchor("a.ts", 88, 120)
        ]
    );
    assert_eq!(state.consumed.len(), 7);
}

#[test]
fn a_bare_number_elsewhere_stays_and_the_nearest_file_wins() {
    let indexed = paths(&[]);
    let mut state = pin_state("a.ts 3 apples b.ts x L5", &indexed);
    pinned_at(&mut state, 0, "a.ts");
    pinned_at(&mut state, 3, "b.ts");
    // Token 1 follows the path token 0, so it binds; token 5 (`L5`) is nearest to `b.ts`.
    line_anchor_pass(&mut state);
    assert_eq!(state.anchors, [anchor("a.ts", 3, 3), anchor("b.ts", 5, 5)]);
    assert!(!state.consumed.contains(&2) && !state.consumed.contains(&4));
}

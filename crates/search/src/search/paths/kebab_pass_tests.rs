// codechi:test zit
//! `kebab_pass`: extension-less kebab basenames.

use super::kebab_pass::kebab_pass;
use super::pin_state_fixture::{paths, pin_state};

#[test]
fn a_kebab_word_naming_an_indexed_basename_stem_is_pinned() {
    let indexed = paths(&["src/background-image-table.tsx", "src/other.ts"]);
    let mut state = pin_state("fix Background-Image-Table rendering", &indexed);
    kebab_pass(&mut state);
    assert_eq!(state.pinned, ["src/background-image-table.tsx"]);
    assert!(state.consumed.contains(&1));
    assert!(state.unresolved.is_empty());
}

#[test]
fn a_kebab_word_naming_nothing_or_too_many_stays_unreported() {
    let indexed = paths(&["a/xx-yy.ts", "b/xx-yy.ts", "c/xx-yy.ts", "d/xx-yy.ts"]);
    let mut state = pin_state("non-blocking xx-yy", &indexed);
    kebab_pass(&mut state);
    assert!(state.pinned.is_empty());
    assert!(state.consumed.is_empty());
    assert!(state.unresolved.is_empty());
}

#[test]
fn short_consumed_and_unkebab_tokens_are_skipped_and_the_pin_budget_stops_the_pass() {
    let indexed = paths(&["a-b.ts", "c-d-e.ts", "f-g-h.ts", "plain.ts"]);
    let mut state = pin_state("a-b c-d-e f-g-h plain", &indexed);
    state.consumed.insert(1);
    state.max_pins = 1;
    kebab_pass(&mut state);
    // `a-b` is under 4 characters, `c-d-e` was taken by an earlier pass, `plain` has no dash.
    assert_eq!(state.pinned, ["f-g-h.ts"]);
    let mut state = pin_state("c-d-e f-g-h", &indexed);
    state.max_pins = 1;
    kebab_pass(&mut state);
    assert_eq!(state.pinned, ["c-d-e.ts"]);
}

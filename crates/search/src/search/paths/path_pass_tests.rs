// codechi:test zit
//! `path_pass`: slashed paths and dotted basenames.

use super::path_pass::path_pass;
use super::pin_state_fixture::{paths, pin_state};
use crate::search::paths::QueryLineAnchor;

#[test]
fn a_slashed_path_and_a_dotted_basename_are_pinned_with_their_lines() {
    let indexed = paths(&["src/app/main.ts", "lib/util.rs"]);
    let mut state = pin_state("look at src/app/main.ts:10-20 and util.rs", &indexed);
    path_pass(&mut state);
    assert_eq!(state.pinned, ["src/app/main.ts", "lib/util.rs"]);
    assert_eq!(
        state.anchors,
        [QueryLineAnchor {
            file: "src/app/main.ts".into(),
            start: 10,
            end: 20
        }]
    );
    assert!(state.consumed.contains(&2) && state.consumed.contains(&4));
}

#[test]
fn an_unresolved_clearly_path_shaped_span_is_consumed_and_reported() {
    let indexed = paths(&["src/a.ts"]);
    let mut state = pin_state("src/missing/file.ts and/or foo.Bar", &indexed);
    path_pass(&mut state);
    assert!(state.pinned.is_empty());
    assert_eq!(state.unresolved, ["src/missing/file.ts"]);
    // `and/or` and `foo.Bar` resolve to nothing and are neither clearly path-shaped nor on disk: both stay.
    assert_eq!(state.consumed.len(), 1);
}

#[test]
fn a_dotless_slashed_span_is_consumed_only_when_it_exists_on_disk() {
    let indexed = paths(&["src/a.ts"]);
    let on_disk = |p: &str| p == "scripts/deploy";
    let mut state = pin_state("scripts/deploy call/2", &indexed);
    state.exists_on_disk = Some(&on_disk);
    path_pass(&mut state);
    assert_eq!(state.unresolved, ["scripts/deploy"]);
    assert!(state.consumed.contains(&0) && !state.consumed.contains(&1));
}

#[test]
fn an_ambiguous_span_is_consumed_and_reported() {
    let indexed = paths(&["a/x.ts", "b/x.ts", "c/x.ts", "d/x.ts"]);
    let mut state = pin_state("x.ts", &indexed);
    path_pass(&mut state);
    assert!(state.pinned.is_empty());
    assert_eq!(state.unresolved, ["x.ts"]);
}

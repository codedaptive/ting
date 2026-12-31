// codechi:test zit
//! `PinState::pinnable_matches`: the per-span budget and narrowing by the symbols a query names.

use super::pin_state_fixture::{paths, pin_state};
use crate::search::paths::QuerySetAsideMatch;

#[test]
fn matches_within_the_budget_are_pinnable_and_more_are_not() {
    let indexed = paths(&["a/x.ts", "b/x.ts", "c/x.ts", "d/x.ts"]);
    let mut state = pin_state("x.ts", &indexed);
    assert_eq!(
        state.pinnable_matches("x.ts", indexed[..3].to_vec()),
        Some(indexed[..3].to_vec())
    );
    assert_eq!(state.pinnable_matches("x.ts", indexed.clone()), None);
    assert!(state.set_aside.is_empty());
}

#[test]
fn the_files_defining_a_named_symbol_are_kept_and_the_rest_set_aside() {
    let indexed = paths(&["a/x.ts", "b/x.ts", "c/x.ts", "d/x.ts"]);
    let defines = |symbol: &str| match symbol {
        "parseQuery" => paths(&["b/x.ts", "z/other.ts"]),
        _ => Vec::new(),
    };
    let mut state = pin_state("parseQuery in x.ts", &indexed);
    state.symbol_files = Some(&defines);
    assert_eq!(
        state.pinnable_matches("x.ts", indexed.clone()),
        Some(paths(&["b/x.ts"]))
    );
    assert_eq!(
        state.set_aside,
        [QuerySetAsideMatch {
            span: "x.ts".into(),
            files: paths(&["a/x.ts", "c/x.ts", "d/x.ts"])
        }]
    );
    // The lookup's answer is kept per token.
    assert!(state.definers_of.contains_key("parseQuery"));
}

#[test]
fn symbols_defined_in_every_match_or_in_none_do_not_narrow() {
    let indexed = paths(&["a/x.ts", "b/x.ts"]);
    let everywhere = |_: &str| paths(&["a/x.ts", "b/x.ts"]);
    let mut state = pin_state("ParseQuery x.ts", &indexed);
    state.symbol_files = Some(&everywhere);
    assert_eq!(
        state.pinnable_matches("x.ts", indexed.clone()),
        Some(indexed.clone())
    );
    let nowhere = |_: &str| Vec::new();
    let mut state = pin_state("ParseQuery x.ts", &indexed);
    state.symbol_files = Some(&nowhere);
    assert_eq!(
        state.pinnable_matches("x.ts", indexed.clone()),
        Some(indexed.clone())
    );
    assert!(state.set_aside.is_empty());
}

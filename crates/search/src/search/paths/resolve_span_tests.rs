// codechi:test zit
//! `resolve_span`.

use super::lower_path_index::LowerPathIndex;
use super::resolve_span::resolve_span;

fn index(paths: &[&str]) -> LowerPathIndex {
    let owned: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
    LowerPathIndex::new(&owned)
}

#[test]
fn exact_match_first_then_segment_aligned_suffixes() {
    let idx = index(&["src/lib/a.ts", "lib/b.ts", "other/xlib/b.ts"]);
    assert_eq!(
        resolve_span("src/lib/a.ts", &idx, 3),
        (vec!["src/lib/a.ts".to_string()], false)
    );
    assert_eq!(
        resolve_span("/abs/repo/src/lib/a.ts", &idx, 3),
        (vec!["src/lib/a.ts".to_string()], false)
    );
    // `lib/b.ts` matches itself and nothing ending in `xlib/b.ts`.
    assert_eq!(
        resolve_span("lib/b.ts", &idx, 3),
        (vec!["lib/b.ts".to_string()], false)
    );
    assert_eq!(
        resolve_span("b.ts", &idx, 3),
        (
            vec!["lib/b.ts".to_string(), "other/xlib/b.ts".to_string()],
            false
        )
    );
}

#[test]
fn over_budget_is_ambiguous_and_nothing_is_empty() {
    let idx = index(&["a/x.ts", "b/x.ts", "c/x.ts"]);
    assert_eq!(resolve_span("x.ts", &idx, 2), (vec![], true));
    assert_eq!(resolve_span("y.ts", &idx, 2), (vec![], false));
}

#[test]
fn walks_at_most_8_suffixes() {
    let idx = index(&["j.ts"]);
    assert_eq!(
        resolve_span("a/b/c/d/e/f/g/h/j.ts", &idx, 3),
        (vec![], false)
    );
    assert_eq!(
        resolve_span("b/c/d/e/f/g/h/j.ts", &idx, 3),
        (vec!["j.ts".to_string()], false)
    );
}

#[test]
fn a_case_colliding_pair_keeps_the_last_spelling_at_the_first_place() {
    let idx = index(&["A/x.ts", "b/x.ts", "a/x.ts"]);
    assert_eq!(
        resolve_span("x.ts", &idx, 3),
        (vec!["a/x.ts".to_string(), "b/x.ts".to_string()], false)
    );
}

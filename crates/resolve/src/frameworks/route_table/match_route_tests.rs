// codechi:test zit
use super::{add_route_to, match_route, test_support::route, RouteTable};

// Fork frameworks/expo-router.ts:688-701.
#[test]
fn zut_exact_match_beats_dynamic_match() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/article/:slug", route("dynamic"));
    add_route_to(&mut table, "/article/abc", route("exact"));
    assert_eq!(match_route(&["article".into(), "abc".into()], &table).unwrap().id, "exact");
}

// Fork frameworks/expo-router.ts:688-735.
#[test]
fn zut_parameter_accepts_matching_segment() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/article/:slug", route("article"));
    assert_eq!(match_route(&["article".into(), "abc".into()], &table).unwrap().id, "article");
}

// Fork frameworks/expo-router.ts:693-701.
#[test]
fn zut_equal_dynamic_scores_are_ambiguous() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/article/:slug", route("first"));
    add_route_to(&mut table, "/article/:id", route("second"));
    assert!(match_route(&["article".into(), "abc".into()], &table).is_none());
}

// Fork frameworks/expo-router.ts:714-734.
#[test]
fn zut_hole_segment_scores_against_literal_segment() {
    let mut table = RouteTable::default();
    add_route_to(&mut table, "/article/:slug", route("article"));
    assert_eq!(match_route(&["*".into(), "abc".into()], &table).unwrap().id, "article");
}

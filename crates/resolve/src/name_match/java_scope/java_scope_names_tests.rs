// codechi:test zut
//! The breadth-first walk of fork `name-matcher.ts:5009-5017`.

use super::java_scope_names::java_scope_names;
use std::collections::HashMap;
use std::collections::HashSet;

fn names(list: &[&str]) -> HashSet<String> {
    list.iter().map(|n| n.to_string()).collect()
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| n.to_string()).collect()
}

/// A fake hierarchy: each type's direct supertypes.
fn walk(around: &[&str], edges: &[(&str, &[&str])]) -> HashSet<String> {
    let supers: HashMap<&str, &[&str]> = edges.iter().copied().collect();
    java_scope_names(strings(around), |name| strings(supers.get(name).copied().unwrap_or(&[])))
}

#[test]
fn the_types_around_and_two_levels_of_supertypes_are_reached() {
    let reached = walk(&["B"], &[("B", &["A", "I"]), ("A", &["Base"]), ("Base", &["Root"])]);
    assert_eq!(reached, names(&["B", "A", "I", "Base", "Root"]));
}

#[test]
fn every_enclosing_type_starts_the_walk() {
    let reached = walk(&["Outer", "Inner"], &[("Inner", &["Listener"])]);
    assert_eq!(reached, names(&["Outer", "Inner", "Listener"]));
}

#[test]
fn a_cycle_ends_the_walk() {
    let reached = walk(&["A"], &[("A", &["B"]), ("B", &["A"])]);
    assert_eq!(reached, names(&["A", "B"]));
}

#[test]
fn nothing_around_reaches_nothing() {
    assert_eq!(walk(&[], &[("A", &["B"])]), names(&[]));
}

#[test]
fn each_name_is_expanded_once() {
    let mut asked = Vec::new();
    java_scope_names(strings(&["B", "B"]), |name| {
        asked.push(name.to_string());
        strings(if name == "B" { &["A", "A"] } else { &[] })
    });
    assert_eq!(asked, ["B", "A"]);
}

/// A chain T0 → T1 → … → T49: the walk stops after forty names, so T39 is reached and T40 is not.
#[test]
fn the_walk_stops_at_forty_names_in_breadth_first_order() {
    let chain: Vec<String> = (0..50).map(|i| format!("T{i}")).collect();
    let reached = java_scope_names(vec!["T0".into()], |name| {
        let next: usize = name[1..].parse().unwrap_or(usize::MAX);
        chain.get(next + 1).cloned().into_iter().collect()
    });
    assert_eq!(reached.len(), 40);
    assert!(reached.contains("T39"));
    assert!(!reached.contains("T40"));
}

/// Breadth first: with a wide first level, the forty are the nearer names, not a deep branch's.
#[test]
fn nearer_supertypes_fill_the_forty_before_deeper_ones() {
    let wide: Vec<String> = (0..39).map(|i| format!("W{i}")).collect();
    let reached = java_scope_names(vec!["B".into()], |name| match name {
        "B" => wide.clone(),
        "W0" => vec!["Deep".into()],
        _ => Vec::new(),
    });
    assert!(reached.contains("W38"));
    assert!(!reached.contains("Deep"));
}

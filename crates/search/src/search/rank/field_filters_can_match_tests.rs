// codechi:test zit
//! `field_filters_can_match`: the early exit for filters no node can pass.

use super::field_filters_can_match::field_filters_can_match;
use super::rank_fixture::{catalog, node};
use crate::search::query::FieldFilters;

fn filters(paths: &[&str], names: &[&str]) -> FieldFilters {
    FieldFilters {
        paths: paths.iter().map(|p| p.to_string()).collect(),
        names: names.iter().map(|n| n.to_string()).collect(),
    }
}

#[test]
fn any_value_found_in_a_lowercased_name_and_in_a_lowercased_path_can_match() {
    let c = catalog(&[
        node("1", "ParseQuery", "src/Query.rs"),
        node("2", "Ärger", "x.rs"),
    ]);
    assert!(field_filters_can_match(
        &c,
        &filters(&["query.rs"], &["nope", "parse"])
    ));
    assert!(field_filters_can_match(&c, &filters(&[], &["ärg"])));
    assert!(!field_filters_can_match(&c, &filters(&["src/q"], &["zzz"])));
    assert!(!field_filters_can_match(&c, &filters(&["lib/"], &[])));
    // Each family is asked on its own: a name and a path from different nodes still pass.
    assert!(field_filters_can_match(&c, &filters(&["x.rs"], &["parse"])));
}

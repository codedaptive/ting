// codechi:test zit
//! `passes_name_filters`.

use crate::search::query::passes_name_filters;
use crate::search::query::FieldFilters;

fn names(values: &[&str]) -> FieldFilters {
    FieldFilters {
        paths: vec![],
        names: values.iter().map(|v| v.to_string()).collect(),
    }
}

#[test]
fn passes_everything_without_name_filters() {
    assert!(passes_name_filters("anything", &names(&[])));
}

#[test]
fn any_name_value_as_a_case_insensitive_literal_substring() {
    let f = names(&["auth", "user"]);
    assert!(passes_name_filters("AuthService", &f));
    assert!(passes_name_filters("getUser", &f));
    assert!(!passes_name_filters("Session", &f));
    // `%` and `_` are plain characters, not wildcards.
    assert!(!passes_name_filters("ab", &names(&["a_b"])));
    assert!(passes_name_filters("A_B", &names(&["a_b"])));
    assert!(passes_name_filters("ÄRGER", &names(&["ärg"])));
}

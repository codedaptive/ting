// codechi:test zit
//! Fork `dart-libraries.ts:40-44`: `makeFilter`.

use std::collections::BTreeSet;

use super::name_filter::NameFilter;

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn dart_no_show_and_an_empty_hide_is_every_name() {
    assert_eq!(NameFilter::new(None, Some(BTreeSet::new())), NameFilter::EVERY);
}

#[test]
fn dart_an_empty_show_lets_nothing_through() {
    assert!(!NameFilter::new(Some(BTreeSet::new()), None).lets("family"));
}

#[test]
fn dart_equal_lists_make_equal_filters() {
    assert_eq!(NameFilter::new(Some(names(&["b", "a"])), None), NameFilter::new(Some(names(&["a", "b"])), None));
}

// codechi:test zit
//! Fork `dart-libraries.ts:47-53`: `composeFilters`.

use std::collections::BTreeSet;

use super::name_filter::NameFilter;

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn dart_every_name_then_a_filter_is_that_filter() {
    let show = NameFilter::new(Some(names(&["a"])), None);
    assert_eq!(NameFilter::EVERY.then(&show), show);
    assert_eq!(show.then(&NameFilter::EVERY), show);
}

#[test]
fn dart_two_shows_keep_the_names_both_show() {
    let first = NameFilter::new(Some(names(&["a", "b"])), None);
    let second = NameFilter::new(Some(names(&["b", "c"])), None);
    assert_eq!(first.then(&second), NameFilter::new(Some(names(&["b"])), None));
}

#[test]
fn dart_two_hides_hide_what_either_hides() {
    let first = NameFilter::new(None, Some(names(&["a"])));
    let second = NameFilter::new(None, Some(names(&["b"])));
    assert_eq!(first.then(&second), NameFilter::new(None, Some(names(&["a", "b"]))));
}

#[test]
fn dart_show_then_hide_of_the_same_name_lets_nothing() {
    let show = NameFilter::new(Some(names(&["family"])), None);
    let hide = NameFilter::new(None, Some(names(&["family"])));
    assert!(!show.then(&hide).lets("family"));
}

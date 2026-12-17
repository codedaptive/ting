// codechi:test zit
//! Fork `dart-libraries.ts:624-630`: `addFilter`.

use std::collections::BTreeSet;

use super::add_filter::add_filter;
use super::name_filter::NameFilter;
use super::namespace::Namespace;

fn show(name: &str) -> NameFilter {
    NameFilter::new(Some(BTreeSet::from([name.to_owned()])), None)
}

#[test]
fn dart_equal_filters_are_kept_once() {
    let mut namespace = Namespace::new();
    add_filter(&mut namespace, "a.dart", show("x"));
    add_filter(&mut namespace, "a.dart", show("x"));
    add_filter(&mut namespace, "a.dart", show("y"));
    assert_eq!(namespace["a.dart"], vec![show("x"), show("y")]);
}

#[test]
fn dart_every_name_takes_the_place_of_the_rest() {
    let mut namespace = Namespace::new();
    add_filter(&mut namespace, "a.dart", show("x"));
    add_filter(&mut namespace, "a.dart", NameFilter::EVERY);
    add_filter(&mut namespace, "a.dart", show("y"));
    assert_eq!(namespace["a.dart"], vec![NameFilter::EVERY]);
}

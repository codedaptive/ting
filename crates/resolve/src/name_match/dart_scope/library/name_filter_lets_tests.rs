// codechi:test zit
//! Fork `dart-libraries.ts:55-57`: `lets`.

use std::collections::BTreeSet;

use super::name_filter::NameFilter;

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn dart_every_name_lets_any_name() {
    assert!(NameFilter::EVERY.lets("anything"));
}

#[test]
fn dart_show_lets_only_its_names() {
    let show = NameFilter::new(Some(names(&["family"])), None);
    assert!(show.lets("family"));
    assert!(!show.lets("other"));
}

#[test]
fn dart_hide_keeps_out_its_names() {
    let hide = NameFilter::new(None, Some(names(&["family"])));
    assert!(!hide.lets("family"));
    assert!(hide.lets("other"));
}

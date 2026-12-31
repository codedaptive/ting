// codechi:test zut
use std::collections::BTreeSet;

use super::definition_delta::definition_delta;

fn pairs(list: &[(&str, &str)]) -> BTreeSet<(String, String)> {
    list.iter().map(|(file, name)| (file.to_string(), name.to_string())).collect()
}

#[test]
fn a_name_moved_between_two_files_is_in_the_delta() {
    let before = pairs(&[("a.rs", "keep"), ("b.rs", "moved")]);
    let after = pairs(&[("a.rs", "keep"), ("a.rs", "moved")]);
    assert_eq!(definition_delta(&before, &after), ["moved"]);
}

#[test]
fn a_name_added_in_one_file_while_another_already_had_it_is_in_the_delta() {
    let before = pairs(&[("a.rs", "collect")]);
    let after = pairs(&[("a.rs", "collect"), ("b.rs", "collect")]);
    assert_eq!(definition_delta(&before, &after), ["collect"]);
}

#[test]
fn identical_sets_give_no_names() {
    let before = pairs(&[("a.rs", "one"), ("b.rs", "two")]);
    let after = pairs(&[("b.rs", "two"), ("a.rs", "one")]);
    assert!(definition_delta(&before, &after).is_empty());
}

#[test]
fn a_removed_file_contributes_all_its_names_sorted_and_distinct() {
    let before = pairs(&[("gone.rs", "zeta"), ("gone.rs", "alpha"), ("kept.rs", "mid"), ("other.rs", "alpha")]);
    let after = pairs(&[("kept.rs", "mid")]);
    assert_eq!(definition_delta(&before, &after), ["alpha", "zeta"]);
}

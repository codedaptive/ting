// codechi:test zit
use super::rank_fixture::{catalog, node};

#[test]
fn a_known_name_matches_under_ascii_case_folding_and_only_exactly() {
    let cat = catalog(&[node("1", "ParseConfig", "f.rs")]);
    assert!(cat.has_lower_name("parseconfig"));
    assert!(cat.has_lower_name("PARSECONFIG"));
    assert!(!cat.has_lower_name("parse"));
}

#[test]
fn non_ascii_letters_are_not_folded_as_sqlite_lower_does_not_fold_them() {
    let cat = catalog(&[node("1", "Ärger", "f.rs")]);
    assert!(cat.has_lower_name("Ärger"));
    assert!(!cat.has_lower_name("ärger"));
}

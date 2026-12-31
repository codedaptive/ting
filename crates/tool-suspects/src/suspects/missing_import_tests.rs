// codechi:test zit
use super::test_facts::{swift_row, TestFacts};
use super::*;

#[test]
fn swift_import_of_a_type_in_the_target_module_counts() {
    let facts = TestFacts { imports: vec!["B.Thing".into()], ..TestFacts::default() };
    assert!(!missing_import(&swift_row(), &mut FactsCache::new(&facts)));
    let facts = TestFacts { imports: vec!["Bee".into(), "A".into()], ..TestFacts::default() };
    assert!(missing_import(&swift_row(), &mut FactsCache::new(&facts)));
}

#[test]
fn abstains_without_asking_imports_when_modules_match_or_are_unknown() {
    let facts = TestFacts::default();
    let mut row = swift_row();
    row.target_file = "Sources/A/other.swift".into();
    assert!(!missing_import(&row, &mut FactsCache::new(&facts)));
    row.target_file = "Other/file.swift".into();
    assert!(!missing_import(&row, &mut FactsCache::new(&facts)));
    assert_eq!(*facts.asked.borrow(), ["cargo", "cargo"]);
}

#[test]
fn rust_root_member_and_named_member_are_different_crates() {
    let facts = TestFacts {
        members: vec![("app".into(), ".".into()), ("lib-x".into(), "lib".into())],
        imports: vec!["lib_x".into()],
        ..TestFacts::default()
    };
    let mut row = swift_row();
    row.caller_language = "rust".into();
    row.target_language = "rust".into();
    row.caller_file = "src/main.rs".into();
    row.target_file = "lib/src/lib.rs".into();
    assert!(!missing_import(&row, &mut FactsCache::new(&facts)));
    let facts = TestFacts { members: facts.members.clone(), ..TestFacts::default() };
    assert!(missing_import(&row, &mut FactsCache::new(&facts)));
}

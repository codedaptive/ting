// codechi:test zit
use super::test_facts::{swift_row, TestFacts};
use super::*;

#[test]
fn every_flag_in_fork_order_when_all_hold() {
    let facts = TestFacts { std_method: true, ..TestFacts::default() };
    let mut cache = FactsCache::new(&facts);
    let mut row = swift_row();
    row.confidence = 0.5;
    assert_eq!(
        edge_flags(&row, 3, &mut cache),
        [SuspectFlag::StdCollision, SuspectFlag::MissingImport, SuspectFlag::SeveralDefinitions, SuspectFlag::LowConfidence]
    );
}

#[test]
fn no_flags_for_an_imported_single_definition_at_the_cutoff() {
    let facts = TestFacts { imports: vec!["B".into()], ..TestFacts::default() };
    let mut cache = FactsCache::new(&facts);
    let mut row = swift_row();
    row.confidence = 0.8;
    assert_eq!(edge_flags(&row, 1, &mut cache), Vec::<SuspectFlag>::new());
}

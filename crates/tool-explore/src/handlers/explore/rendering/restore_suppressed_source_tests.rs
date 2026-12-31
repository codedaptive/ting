// codechi:test rit
use super::explore_render_fixture_tests::*;
use super::*;
use ::search::search::js_length;
#[test]
fn restoration_is_funded_by_the_actual_replacement_and_keeps_only_full_source_proof() {
    let mut section = section();
    section
        .full_ranges
        .push(crate::explore::session::ExploreLineRange { start: 8, end: 8 });
    let expected_proof = section.full_proof_ranges.clone();
    let mut l = ledger(vec![section], 10_000);
    restore_suppressed_source(&mut l);
    assert_eq!(l.total_chars, js_length(&section_text(&l.sections[0])));
    assert_eq!(l.sections[0].ranges, expected_proof);
    assert!(l.sections[0].covered.is_empty());
    assert_eq!(l.new_source_chars, js_length(&l.sections[0].body));
    assert_eq!(l.files_included, 1);
}
#[test]
fn one_character_short_of_a_complete_restoration_keeps_the_pointer() {
    let mut reference = ledger(vec![section()], 10_000);
    restore_suppressed_source(&mut reference);
    let mut capped = ledger(vec![section()], reference.total_chars - 1);
    restore_suppressed_source(&mut capped);
    assert!(capped.sections[0].body.is_empty());
    assert!(capped.sections[0].ranges.is_empty());
    assert_eq!(capped.new_source_chars, 0);
}
#[test]
fn new_source_prevents_an_anti_abandonment_restoration() {
    let mut l = ledger(vec![section()], 10_000);
    l.new_source_chars = 1;
    restore_suppressed_source(&mut l);
    assert!(l.sections[0].body.is_empty());
}

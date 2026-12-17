// codechi:test zut
use super::scan_property_override::scan_property_override;

/// Scans the `property` keyword at `start` (8 units long).
fn scan(s: &str, start: usize) -> (usize, Vec<(usize, usize)>) {
    let mut ranges = Vec::new();
    let resume = scan_property_override(&s.encode_utf16().collect::<Vec<u16>>(), start, start + 8, &mut ranges);
    (resume, ranges)
}

#[test]
fn an_override_is_ranged_to_its_semicolon() {
    assert_eq!(scan("property OwnsObjects; x", 0), (21, vec![(0, 21)]));
    assert_eq!(scan("property Cursor default crIBeam;", 0), (32, vec![(0, 32)]));
}

#[test]
fn a_class_override_takes_its_class_word() {
    assert_eq!(scan("  class property Tag;", 8), (21, vec![(2, 21)]));
}

#[test]
fn a_typed_or_indexed_property_is_left_alone() {
    assert_eq!(scan("property Lines: TStrings read F;", 0), (8, vec![]));
    assert_eq!(scan("property Items[I: Integer]: T;", 0), (8, vec![]));
}

#[test]
fn no_name_or_no_semicolon_is_left_alone() {
    assert_eq!(scan("property ;", 0), (8, vec![]));
    assert_eq!(scan("property X", 0), (8, vec![]));
}

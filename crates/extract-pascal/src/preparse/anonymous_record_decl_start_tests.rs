// codechi:test zut
use super::anonymous_record_decl_start::anonymous_record_decl_start;

/// The declaration start for the `record` keyword that ends `s`.
fn start(s: &str) -> Option<usize> {
    let units: Vec<u16> = s.encode_utf16().collect();
    anonymous_record_decl_start(&units, units.len() - 6)
}

#[test]
fn a_field_list_starts_at_its_first_name() {
    assert_eq!(start("  A, B: record"), Some(2));
    assert_eq!(start("x; Data: packed record"), Some(3));
}

#[test]
fn an_array_of_records_reads_back_past_its_bounds() {
    assert_eq!(start("X: packed array[0..3] of packed record"), Some(0));
    assert_eq!(start("TName = array[1..2] of record"), Some(0));
}

#[test]
fn a_named_record_type_and_other_shapes_are_none() {
    assert_eq!(start("TName = record"), None);
    assert_eq!(start("X: set of record"), None);
    assert_eq!(start("record"), None);
    assert_eq!(start(": record"), None);
}

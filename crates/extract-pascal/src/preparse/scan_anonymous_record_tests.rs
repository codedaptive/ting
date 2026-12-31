// codechi:test zut
use super::scan_anonymous_record::scan_anonymous_record;

type Words = Vec<(usize, usize, &'static str)>;

/// Scans the `record` keyword at `start`.
fn scan(s: &str, start: usize) -> (usize, Vec<(usize, usize)>, Words) {
    let (mut ranges, mut words) = (Vec::new(), Vec::new());
    let resume =
        scan_anonymous_record(&s.encode_utf16().collect::<Vec<u16>>(), start, start + 6, &mut ranges, &mut words);
    (resume, ranges, words)
}

#[test]
fn a_field_record_is_written_over_by_string_and_its_fields_ranged() {
    // "A: record X: Byte; end;": record 3..9, its end closes at 22.
    assert_eq!(scan("A: record X: Byte; end;", 3), (22, vec![(9, 22)], vec![(3, 9, "string")]));
}

#[test]
fn a_packed_record_is_written_over_from_packed() {
    // "A: packed record X: Byte; end;": packed 3..9, record 10..16, closes at 29.
    assert_eq!(scan("A: packed record X: Byte; end;", 10), (29, vec![(9, 29)], vec![(3, 9, "string")]));
}

#[test]
fn a_last_field_gets_a_semicolon_over_its_end() {
    // "A: record X: Byte; end end": the record's end is 19..22.
    assert_eq!(
        scan("A: record X: Byte; end end", 3),
        (22, vec![(9, 19)], vec![(3, 9, "string"), (19, 22, ";")])
    );
}

#[test]
fn a_named_type_a_generic_constraint_or_no_follower_is_left_alone() {
    assert_eq!(scan("T = record X: Byte; end;", 4), (10, vec![], vec![]));
    assert_eq!(scan("<T: record>", 4), (10, vec![], vec![]));
    assert_eq!(scan("R: record; end;", 3), (9, vec![], vec![]));
    assert_eq!(scan("A: record X: Byte; end Y", 3), (9, vec![], vec![]));
}

// codechi:test zut
use super::record_end::record_end;

fn end(s: &str) -> Option<usize> {
    record_end(&s.encode_utf16().collect::<Vec<u16>>(), 0)
}

#[test]
fn fields_end_after_their_end() {
    assert_eq!(end(" X, Y: Integer; end;"), Some(19));
    assert_eq!(end(" A: record B: Byte; end; end"), Some(28));
}

#[test]
fn declaration_words_in_a_field_type_are_fields() {
    assert_eq!(end(" OnIdle: procedure of object; end"), Some(33));
    assert_eq!(end(" F: function(const A: T): Integer; end"), Some(38));
}

#[test]
fn declarations_an_equals_or_no_end_are_no_record() {
    assert_eq!(end(" procedure X; end"), None);
    assert_eq!(end(" X = 1; end"), None);
    assert_eq!(end(" X; "), None);
}

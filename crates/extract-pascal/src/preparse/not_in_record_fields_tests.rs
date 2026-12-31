// codechi:test zut
use super::not_in_record_fields::not_in_record_fields;

#[test]
fn declaration_and_visibility_words_are_not_fields() {
    for word in ["begin", "class", "implementation", "procedure", "property", "var", "strict", "published"] {
        assert!(not_in_record_fields(word), "{word}");
    }
}

#[test]
fn field_words_are() {
    for word in ["case", "end", "record", "first", "integer", "of", ""] {
        assert!(!not_in_record_fields(word), "{word}");
    }
}

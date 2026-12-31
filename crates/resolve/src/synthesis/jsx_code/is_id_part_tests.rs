// codechi:test zut
use super::is_id_part::is_id_part;

#[test]
fn digits_and_identifier_starts_continue_an_identifier() {
    // 4fdda779 jsx-code.ts:62: '0'..'9' (48..57) and every identifier start.
    for c in [48, 57, 97, 36, 95, 233] {
        assert!(is_id_part(c), "{c}");
    }
}

#[test]
fn name_punctuation_does_not() {
    // 4fdda779 jsx-code.ts:62: '-' 45, '.' 46, ':' 58 belong to a JSX name only (line 64), not an identifier.
    for c in [45, 46, 58, 32, u32::MAX] {
        assert!(!is_id_part(c), "{c}");
    }
}

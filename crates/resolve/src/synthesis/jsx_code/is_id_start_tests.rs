// codechi:test zut
use super::is_id_start::is_id_start;

#[test]
fn letters_dollar_underscore_and_non_ascii_start_an_identifier() {
    // 4fdda779 jsx-code.ts:60-61: a-z, A-Z, `$`, `_`, any unit past 127 that is no space ('é' 233, '中' 20013).
    for c in [97, 122, 65, 90, 36, 95, 233, 20013] {
        assert!(is_id_start(c), "{c}");
    }
}

#[test]
fn digits_spaces_punctuation_and_the_end_do_not() {
    // 4fdda779 jsx-code.ts:60-61: '0' 48, '-' 45, '<' 60, NBSP 0xa0 and BOM 0xfeff (spaces), NaN past the end.
    for c in [48, 57, 45, 60, 0xa0, 0xfeff, u32::MAX] {
        assert!(!is_id_start(c), "{c}");
    }
}

// codechi:test zut
use super::is_name_part::is_name_part;

#[test]
fn dash_dot_and_colon_join_a_jsx_name() {
    // 4fdda779 jsx-code.ts:63-64: identifier parts plus '-' 45, '.' 46, ':' 58.
    for c in [45, 46, 58, 97, 48] {
        assert!(is_name_part(c), "{c}");
    }
}

#[test]
fn tag_punctuation_ends_a_jsx_name() {
    // 4fdda779 jsx-code.ts:63-64: '/' 47, '>' 62, '<' 60, '=' 61, space.
    for c in [47, 62, 60, 61, 32] {
        assert!(!is_name_part(c), "{c}");
    }
}

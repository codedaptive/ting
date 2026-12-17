// codechi:test zut
use super::group_end::group_end;

// PARAM_PAREN and PARAM_BRACE, 4fdda779 name-matcher.ts:14024-14025: a group two levels deep, nothing deeper.

#[test]
fn flat_group_ends_past_its_closer() {
    assert_eq!(group_end(b"(a, b) => x", 0, b'(', b')'), Some(6));
}

#[test]
fn second_level_is_held() {
    assert_eq!(group_end(b"(a(b)c)", 0, b'(', b')'), Some(7));
    assert_eq!(group_end(b"{ a: { b } }", 0, b'{', b'}'), Some(12));
}

#[test]
fn third_level_is_not_a_group() {
    assert_eq!(group_end(b"(a(b(c)))", 0, b'(', b')'), None);
}

#[test]
fn unclosed_group_is_not_a_group() {
    assert_eq!(group_end(b"(a", 0, b'(', b')'), None);
}

// codechi:test zut
use super::initializer_at::initializer_at;

// 4fdda779 frameworks/react.ts:1763-1779: past the `=`, a `: Type`'s brackets and strings stepped over; -1 (here
// `None`) at a `;`, `,`, `}` or `)` first.

#[test]
fn plain_initializer() {
    assert_eq!(initializer_at("A = 1", 1), Some(3));
}

#[test]
fn object_type_is_stepped_over() {
    assert_eq!(initializer_at("A: { a: 1 } = x", 1), Some(13));
}

#[test]
fn arrow_and_equality_are_no_initializer() {
    assert_eq!(initializer_at("A => b = 1", 1), Some(8));
    assert_eq!(initializer_at("A == b = 1", 1), Some(8));
}

#[test]
fn comma_in_type_arguments_ends_the_declarator() {
    // `<` is no bracket here, so the fork stops at the comma.
    assert_eq!(initializer_at("A: Map<K, V> = x", 1), None);
}

#[test]
fn no_initializer() {
    assert_eq!(initializer_at("A;", 1), None);
    assert_eq!(initializer_at("A", 1), None);
}

#[test]
fn unclosed_string_is_none() {
    assert_eq!(initializer_at("A: 'x = 1", 1), None);
}

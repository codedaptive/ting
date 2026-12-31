// codechi:test zit
use super::at::at;
use super::none::NONE;

#[test]
fn gives_the_code_point_of_the_char_at_the_index() {
    // 4fdda779 jsx-code.ts:164: `charCodeAt(i)`; 'b' is 98, 'é' is 233.
    assert_eq!(at(&['a', 'b'], 1), 98);
    assert_eq!(at(&['é'], 0), 233);
}

#[test]
fn gives_none_past_the_end() {
    // 4fdda779 jsx-code.ts:77: `charCodeAt` past the end is NaN, which the lexer reads as `NONE`.
    assert_eq!(at(&['a'], 1), NONE);
    assert_eq!(at(&[], 0), u32::MAX);
}

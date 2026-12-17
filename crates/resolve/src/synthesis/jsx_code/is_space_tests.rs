// codechi:test zut
use super::is_space::is_space;

#[test]
fn holds_the_eight_space_codes() {
    // 4fdda779 jsx-code.ts:58-59
    for c in [32, 10, 13, 9, 11, 12, 0xa0, 0xfeff] {
        assert!(is_space(c), "{c}");
    }
}

#[test]
fn holds_nothing_else() {
    // 4fdda779 jsx-code.ts:58-59: U+2028 and U+3000 are not on the list; NaN is no space.
    for c in [97, 48, 0x2028, 0x3000, u32::MAX] {
        assert!(!is_space(c), "{c}");
    }
}

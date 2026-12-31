// codechi:test zut
use super::HOLE;

// Fork frameworks/expo-router.ts:170: `HOLE = '\u0000'`.
#[test]
fn zut_hole_is_the_nul_character() {
    assert_eq!(HOLE, "\u{0}");
}

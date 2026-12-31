// codechi:test zut
use super::PROJECT_FLAG_PINNED;

#[test]
fn pinned_is_bit_zero() {
    assert_eq!(PROJECT_FLAG_PINNED, 1);
}

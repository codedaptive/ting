// codechi:test zut
use crate::orphans::mention_pattern_bytes;

#[test]
fn budget_is_platform_sized() {
    if cfg!(windows) {
        assert_eq!(mention_pattern_bytes(), 16_384);
    } else {
        assert_eq!(mention_pattern_bytes(), 65_536);
    }
}

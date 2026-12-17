// codechi:test zut
use super::is_top_level;

#[test]
fn zut_levels_01_66_and_77() {
    for level in [1, 66, 77] {
        assert!(is_top_level(level), "{level}");
    }
    for level in [2, 5, 49, 88] {
        assert!(!is_top_level(level), "{level}");
    }
}

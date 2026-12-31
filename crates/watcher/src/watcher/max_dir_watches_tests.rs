// codechi:test zut
use super::max_dir_watches::max_dir_watches;

#[test]
fn a_positive_whole_number_or_the_default() {
    assert_eq!(max_dir_watches(Some("10")), 10);
    assert_eq!(max_dir_watches(None), 50_000);
    for raw in ["", "0", "-5", "1.5", "ten", " 10"] {
        assert_eq!(max_dir_watches(Some(raw)), 50_000, "{raw:?}");
    }
}

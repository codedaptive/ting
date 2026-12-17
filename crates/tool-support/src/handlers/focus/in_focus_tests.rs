// codechi:test zut
use super::in_focus;

#[test]
fn compares_whole_segments_and_distinguishes_unfiltered_from_empty_focus() {
    let prefixes = vec!["src".into(), "lib/core".into()];
    for path in ["src", "src/a.rs", "lib/core/b.rs"] {
        assert!(in_focus(path, Some(&prefixes)));
    }
    for path in ["srcx/a.rs", "lib/corex/b.rs", "lib/c.rs"] {
        assert!(!in_focus(path, Some(&prefixes)));
    }
    assert!(in_focus("anywhere", None));
    assert!(!in_focus("src/a.rs", Some(&[])));
}

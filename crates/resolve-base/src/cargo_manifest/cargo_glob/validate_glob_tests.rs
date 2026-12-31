// codechi:test zit
use super::{validate_glob, CargoGlob, GlobNode};

#[test]
fn cargo_glob_absent_capture_references_use_legacy_octal() {
    // Oracle: with no capture, \\1 is U+0001; with one capture, \\1 refers to it. JS RegExp has no u flag.
    let mut node = GlobNode::DecimalEscape(vec![49]);
    validate_glob(&mut node, &mut 0);
    assert!(matches!(node, GlobNode::Literal(text) if text == [1]));
    for (pattern, yes, no) in [
        (r"\1*", "\u{1}", "1"),
        (r"(a)\1*", "aa", "a1"),
        (r"(a)\2*", "a\u{2}", "aa"),
        (r"\8*", "8", "\u{8}"),
        (r"\11*", "\t", "11"),
        (r"\400*", " 0", "\u{100}"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern:?}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern:?}: {no:?}");
    }
}

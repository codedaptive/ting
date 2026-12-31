// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_regex_shorthands_use_js_ascii_word_and_whitespace_sets() {
    // Oracle: pm(p,{dot:false})(path); \w is ASCII, and JS \s includes FEFF but excludes U+0085.
    for (pattern, yes, no) in [
        (r"\d*", "1", "d"),
        (r"\D*", "a", "1"),
        (r"\w*", "_", "é"),
        (r"\W*", "-", "a"),
        (r"\s*", "\u{feff}", "\u{85}"),
        (r"\S*", "a", " "),
        (r"[\D]*", "a", "1"),
        (r"[\W]*", "-", "a"),
        (r"[\S]*", "a", " "),
        (r"[\s]*", "\u{feff}", "\u{85}"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern}: {no:?}");
    }
}

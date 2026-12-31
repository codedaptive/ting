// codechi:test zit
use super::CargoGlob;

#[test]
fn cargo_glob_escaped_letters_and_boundaries_remain_distinct() {
    // Oracle: al\pha* matches alpha; \balpha* does not match balpha.
    assert!(CargoGlob::new(r"crates/al\pha*")
        .unwrap()
        .is_match("crates/alpha"));
    assert!(!CargoGlob::new(r"crates/\balpha*")
        .unwrap()
        .is_match("crates/balpha"));
}

#[test]
fn cargo_glob_encoded_control_octal_and_surrogate_escapes_match_js() {
    // Oracle: pm(p,{dot:false}) retains these escapes in its non-unicode RegExp, including inside classes.
    for (pattern, yes, no) in [
        (r"\x41*", "A", "x41"),
        (concat!(r"(?<n>a)\k<\u", "006e>*"), "aa", "ab"),
        (concat!(r"(?<n>a)\k<\u", "{6e}>*"), "aa", "ab"),
        (concat!(r"\u", "0041*"), "A", "u0041"),
        (r"\cA*", "\u{1}", "cA"),
        (r"\0*", "\0", "0"),
        (r"\08*", "\08", "08"),
        (concat!(r"\u", "D83D", r"\u", "DE42*"), "🙂", "x"),
        (r"[\x41]*", "[A]", "x"),
        (r"[\c0]*", "\u{10}", "0"),
        (r"[\1]*", "\u{1}", "1"),
        (r"[\d-a]*", "-", "b"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern}: {no:?}");
    }
}

// codechi:test zit
use super::{CargoGlob, CargoGlobError};

#[test]
fn cargo_glob_length_is_the_javascript_utf16_limit() {
    // Oracle parse.js 364–369: 65536 UTF-16 units compile, 65537 throw, for ASCII and surrogate pairs.
    for prefix in ["a".repeat(65535), format!("{}🙂", "a".repeat(65533))] {
        let allowed = format!("{prefix}*");
        let glob = CargoGlob::new(&allowed).unwrap();
        assert!(glob.is_match(&format!("{prefix}b")));
        assert!(!glob.is_match("other"));
        assert_eq!(
            CargoGlob::new(&format!("{allowed}a")).unwrap_err(),
            CargoGlobError::TooLong { units: 65537 }
        );
    }
}

#[test]
fn cargo_glob_compiles_regex_forms_and_reports_only_picomatch_throws() {
    // Oracle: picomatch 4.0.7 makeRe(p,{dot:false}).source and pm(p,{dot:false})(path).
    // Lookbehind/named groups pass through to JS RegExp; {10..12} emits [10-12], not numeric expansion.
    for (pattern, yes, no) in [
        ("crates/a(?<=a)b*", "crates/ab", "crates/ac"),
        (r"crates/(?<name>a)\k<name>*", "crates/aa", "crates/ab"),
        (r"crates/\d*", "crates/1", "crates/d"),
        (r"crates/\x61*", "crates/a", "crates/x61"),
        (r"crates/[\d]*", "crates/1", "crates/d"),
        (r"crates/\1*", "crates/\u{1}", "crates/1"),
        ("crates/{10..12}*", "crates/10", "crates/alpha"),
        ("crates/[[:unknown:]]*", "crates/u]", "crates/u"),
    ] {
        let glob = CargoGlob::new(pattern).unwrap();
        assert!(glob.is_match(yes), "{pattern:?}: {yes:?}");
        assert!(!glob.is_match(no), "{pattern:?}: {no:?}");
    }
    // lib/picomatch.js 58–60 throws for empty input. The fork's extractQuotedValues filters empty members,
    // so an empty string cannot reach expandGlobMember through getCargoWorkspaceCrateMap.
    assert_eq!(
        CargoGlob::new("").unwrap_err(),
        CargoGlobError::Throws {
            reason: "Expected a non-empty string".into()
        }
    );
    // Oracle: 1,000 nested @() captures compile and accept a, not b; this exceeds 64 without recursion.
    let nested = format!("{}a{}*", "@(".repeat(1000), ")".repeat(1000));
    let glob = CargoGlob::new(&nested).unwrap();
    assert!(glob.is_match("a"));
    assert!(!glob.is_match("b"));
}

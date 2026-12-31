// codechi:test zit
use super::compile_glob::compile_glob;

#[test]
fn zut_regex_once_u1_invalid_segment_matches_no_folder() {
    let segments = compile_glob("a{b");
    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].text, "a{b");
    assert!(segments[0].wildcard);
    assert!(!segments[0].globstar);
    let re = segments[0].re.as_ref().unwrap();
    for folder in ["", "a", "ab", "a{b", "never", "anything"] {
        assert!(!re.is_match(folder), "{folder:?}");
    }
}

#[test]
fn zut_regex_once_u1_segments_escape_metacharacters_and_stay_within_folder() {
    let segments = compile_glob("./pkg.+*/{one,two}/**");
    assert_eq!(segments.len(), 3);
    let first = segments[0].re.as_ref().unwrap();
    assert!(first.is_match("pkg.+extra"));
    assert!(!first.is_match("pkgZZextra"));
    assert!(!first.is_match("pkg.+/extra"));
    let second = segments[1].re.as_ref().unwrap();
    assert!(second.is_match("one"));
    assert!(second.is_match("two"));
    assert!(!second.is_match("one-more"));
    assert!(segments[2].globstar);
    assert!(segments[2].re.is_none());
}

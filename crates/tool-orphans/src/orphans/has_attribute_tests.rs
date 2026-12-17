// codechi:test zut
use crate::orphans::has_attribute;
use regex::Regex;

#[test]
fn fallback_walks_attributes_comments_and_blanks_but_not_code() {
    let attr = Regex::new(r"#\[\s*(?:[A-Za-z_]\w*::)*test\b|#\[\s*rstest\b").unwrap();
    assert!(has_attribute(&["#[tokio::test]", "// comment", "", "#[allow(dead_code)]", "fn smoke() {}"], 5, Some(&attr)));
    assert!(!has_attribute(&["#[test]", "fn prior() {}", "fn live() {}"], 3, Some(&attr)));
    assert!(!has_attribute(&["// #[test]", "fn live() {}"], 2, Some(&attr)));
    assert!(!has_attribute(&["#[test]", "fn smoke() {}"], 2, None));
}

#[test]
fn fallback_limits_lookback_to_five_lines() {
    let attr = Regex::new(r"@Test\b").unwrap();
    assert!(has_attribute(&["@Test", "// a", "// b", "// c", "// d", "func f() {}"], 6, Some(&attr)));
    assert!(!has_attribute(&["@Test", "// a", "// b", "// c", "// d", "// e", "func f() {}"], 7, Some(&attr)));
}

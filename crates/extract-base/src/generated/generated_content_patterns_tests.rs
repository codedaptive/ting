// codechi:test zut
use super::generated_content_patterns::GENERATED_CONTENT_PATTERNS;

#[test]
fn every_marker_compiles() {
    assert_eq!(GENERATED_CONTENT_PATTERNS.len(), 8);
    assert!(GENERATED_CONTENT_PATTERNS.iter().all(Option::is_some));
}

#[test]
fn the_at_generated_tag_must_stand_alone() {
    let tag = GENERATED_CONTENT_PATTERNS[2].as_ref().unwrap();
    assert!(tag.is_match(" * @generated SignedSource<<x>>"));
    assert!(tag.is_match("@generated"));
    assert!(!tag.is_match("build@generated.example.com"));
    assert!(!tag.is_match("@@generated"));
    assert!(!tag.is_match("\u{e9}@generated"));
}

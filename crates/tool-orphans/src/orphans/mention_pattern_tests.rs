// codechi:test zut
use crate::orphans::mention_pattern;

#[test]
fn pattern_uses_unicode_identifier_boundaries_and_escapes_dollars() {
    let names = vec!["foo".to_string(), "b$c".to_string(), "日本".to_string()];
    assert_eq!(
        mention_pattern(&names),
        r"(?:^|[^\p{L}\p{N}_$])(?:foo|b\$c|日本)(?:[^\p{L}\p{N}_$]|$)"
    );
}

#[test]
fn empty_pattern_preserves_the_fork_overhead() {
    assert_eq!(
        mention_pattern(&[]),
        r"(?:^|[^\p{L}\p{N}_$])(?:)(?:[^\p{L}\p{N}_$]|$)"
    );
}

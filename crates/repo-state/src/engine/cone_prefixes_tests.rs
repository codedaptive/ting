// codechi:test zut
use super::cone_prefixes::cone_prefixes;

#[test]
fn cone_prefixes_extracts_positive_directory_patterns() {
    for (patterns, expected) in [
        (vec!["/*", "!/*/", "/a/", "!/a/*/", "/a/b/"], vec!["a", "a/b"]),
        (vec![], vec![]),
        (vec!["*.rs", "!/a/*/"], vec![]),
    ] {
        let input: Vec<String> = patterns.iter().map(|s| (*s).into()).collect();
        assert_eq!(cone_prefixes(&input), expected, "{patterns:?}");
    }
}

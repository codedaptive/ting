// codechi:test zut
use super::affected_asks_for_json::affected_asks_for_json;

#[test]
fn zut_affected_asks_for_json() {
    for (words, expected) in [
        ("a.rs -j", true),
        ("--json", true),
        ("-j --help", false),
        ("a.rs", false),
        ("-- -j", false),
    ] {
        let args: Vec<_> = words.split_whitespace().map(String::from).collect();
        assert_eq!(affected_asks_for_json(&args), expected, "{words}");
    }
}

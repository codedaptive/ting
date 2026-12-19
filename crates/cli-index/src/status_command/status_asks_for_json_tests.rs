// codechi:test zut
use super::status_asks_for_json::status_asks_for_json;

#[test]
fn zut_status_asks_for_json() {
    for (words, expected) in [
        ("-j", true),
        ("-jj", true),
        ("--json", true),
        ("-- -j", false),
        ("", false),
        ("-x", false),
    ] {
        let args: Vec<_> = words.split_whitespace().map(String::from).collect();
        assert_eq!(status_asks_for_json(&args), expected, "{words}");
    }
}

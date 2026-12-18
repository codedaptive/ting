// codechi:test zut
use super::context_asks_for_json::context_asks_for_json;

#[test]
fn zut_context_asks_for_json_as_the_cli_reads_its_format() {
    for (words, expected) in [
        ("task --format json", true),
        ("task --format=json", true),
        ("task -f json", true),
        ("task -fjson", true),
        ("task --format json --format markdown", false),
        ("task --format markdown", false),
        ("task -- --format json", false),
        ("task --json", false),
        ("task", false),
        ("--format json", false),
    ] {
        let args: Vec<_> = words.split_whitespace().map(String::from).collect();
        assert_eq!(context_asks_for_json(&args), expected, "{words}");
    }
}

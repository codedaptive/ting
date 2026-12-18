// codechi:test zut
use super::asks_for_json::asks_for_json;

#[test]
fn zut_output_flags_before_the_terminator() {
    for (command, words, expected) in [
        ("grep", "pattern --json --", true),
        ("grep", "-- --json", false),
        ("status", "-j", true),
        ("status", "-- -j", false),
        ("status", "", false),
        ("grep", "-j", false),
        ("stats", "-j", false),
        ("project", "-j", false),
        ("context", "task --format json", true),
        ("context", "task --format=json", true),
        ("context", "task --format json --format markdown", false),
        ("context", "task --format markdown", false),
        ("context", "task -- --format json", false),
        ("context", "task", false),
        ("files", "--format json", false),
    ] {
        let args: Vec<_> = words.split_whitespace().map(String::from).collect();
        assert_eq!(asks_for_json(command, &args), expected, "{command} {words}");
    }
}

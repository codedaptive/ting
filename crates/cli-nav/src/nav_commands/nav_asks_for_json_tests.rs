// codechi:test zut
use super::nav_asks_for_json::nav_asks_for_json;

#[test]
fn zut_nav_asks_for_json() {
    for (command, words, expected) in [
        ("files", "-j", true),
        ("files", "--json", true),
        ("query", "x -j", true),
        ("callers", "x -j", true),
        ("callees", "x -jl5", true),
        ("node", "x -j", true),
        ("tests", "-j", true),
        ("implementations", "x -j", true),
        ("cycles", "-j", true),
        ("impact", "x -j", true),
        ("impact", "x -- -j", false),
        ("files", "-p -j", false),
        ("files", "", false),
        ("files", "-j --bogus", false),
        ("status", "-j", false),
    ] {
        let args: Vec<_> = words.split_whitespace().map(String::from).collect();
        assert_eq!(nav_asks_for_json(command, &args), expected, "{command} {words}");
    }
}

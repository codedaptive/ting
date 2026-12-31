// codechi:test zut
use super::is_pascal_data_name;

// The fork's PASCAL_DATA_NAME (tree-sitter.ts:814) evaluated by node on each name.
#[test]
fn matches_the_forks_regex() {
    let cases = [
        ("FCount", true),
        ("Fcount", false),
        ("TList", true),
        ("EAbort", true),
        ("IFoo", false),
        ("MAX_PATH", true),
        ("CRLF", true),
        ("ERR_get_error", false),
        ("Ready", false),
        ("A", true),
        ("FA", true),
        ("Fo", false),
        ("", false),
        ("X1_", true),
        ("TA", true),
    ];
    for (name, expected) in cases {
        assert_eq!(is_pascal_data_name(name), expected, "{name}");
    }
}

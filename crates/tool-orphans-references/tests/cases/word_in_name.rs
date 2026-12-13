use tool_orphans_references::references::word_in_name;

#[test]
fn test_names_match_whole_words_only() {
    for (test, name, expected) in [
    ("test_get", "get", Some((5, 8))),
    ("get_returns_none", "get", Some((0, 3))),
    ("test_getter", "get", None),
    ("test_Get", "Get", Some((5, 8))),
    ("GetUser", "Get", None),
    ("test_GetUser", "Get", None),
    ("TestGet", "Get", None),
    ] {
        assert_eq!(word_in_name(test, name), expected, "{:?}", (test, name));
    }
}

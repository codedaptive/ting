use cli_support_help::commander_help_item;

#[test]
fn help_wraps_at_word_boundaries_without_splitting_hyphenated_terms() {
    let description = "List call edges the resolver bound by name only (std-collision, missing-import, low-confidence)";
    let text = commander_help_item("suspects [options]", 34, description);
    assert!(text.lines().count() > 1);
    assert!(text.contains("suspects [options]"));
    let words = text.split_whitespace().skip(2).collect::<Vec<_>>();
    assert_eq!(words, description.split_whitespace().collect::<Vec<_>>());
}

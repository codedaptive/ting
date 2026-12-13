use tool_support_text::number_source_lines;
#[test]
fn preserves_whitespace_unicode_and_the_final_empty_line() {
    for (text, start, want) in
        [("  a\t😀\r\n", 10, "10\t  a\t😀\r\n11\t"), ("", 1, "1\t"), ("a\nb\nc", 5, "5\ta\n6\tb\n7\tc")]
    {
        assert_eq!(number_source_lines(text, start), want);
    }
}

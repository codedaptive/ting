use crate::status_text_facts::status_text_facts;

fn status_text_facts_rows() {
    crate::cases::check(1, [
        ("status_text_facts_reads_count_and_ordered_language_names_with_or_without_suffixes",
            ("**Ting Status**\n\n**Total nodes:** 71913\n\n**Languages:**\n- c: 2 (1 with symbols)\n- rust: 869 (862 with symbols)\n- yaml: 12\n--- exit 0 ---\n", Some((71913, vec![String::from("c"), String::from("rust"), String::from("yaml")])))),
        ("status_text_facts_requires_total_nodes_line",
            ("**Ting Status**\n\n**Languages:**\n- rust: 4\n--- exit 0 ---\n", None)),
        ("status_text_facts_returns_empty_languages_without_language_heading",
            ("**Total nodes:** 0\n\n**Nodes by Kind:**\n- class: 934\n", Some((0, vec![])))),
        ("status_text_facts_ignores_bullets_before_languages",
            ("**Total nodes:** 934\n\n**Nodes by Kind:**\n- class: 934\n\n**Languages:**\n- rust: 2\n", Some((934, vec![String::from("rust")])))),
        ("status_text_facts_stops_languages_at_blank_line",
            ("**Total nodes:** 7\n**Languages:**\n- rust: 2\n\n- class: 5\n", Some((7, vec![String::from("rust")])))),
        ("status_text_facts_stops_languages_at_next_heading",
            ("**Total nodes:** 7\n**Languages:**\n- rust: 2\n**Nodes by Kind:**\n- class: 5\n", Some((7, vec![String::from("rust")])))),
        ("status_text_facts_stops_languages_at_exit_marker",
            ("**Total nodes:** 7\n**Languages:**\n- rust: 2\n--- exit 0 ---\n- class: 5\n", Some((7, vec![String::from("rust")])))),
    ], |(text, expected)| {
        assert_eq!(status_text_facts(text), expected);
    });
}

case_table! { status_text_facts_rows, }

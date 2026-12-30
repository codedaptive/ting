// codechi:test zut
use crate::status_text_facts::status_text_facts;

#[test]
fn status_text_facts_reads_count_and_ordered_language_names_with_or_without_suffixes() {
    let text = "**Ting Status**\n\n**Total nodes:** 71913\n\n**Languages:**\n- c: 2 (1 with symbols)\n- rust: 869 (862 with symbols)\n- yaml: 12\n--- exit 0 ---\n";
    assert_eq!(
        status_text_facts(text),
        Some((71913, vec!["c".into(), "rust".into(), "yaml".into()]))
    );
}

#[test]
fn status_text_facts_requires_total_nodes_line() {
    let text = "**Ting Status**\n\n**Languages:**\n- rust: 4\n--- exit 0 ---\n";
    assert_eq!(status_text_facts(text), None);
}

#[test]
fn status_text_facts_returns_empty_languages_without_language_heading() {
    let text = "**Total nodes:** 0\n\n**Nodes by Kind:**\n- class: 934\n";
    assert_eq!(status_text_facts(text), Some((0, vec![])));
}

#[test]
fn status_text_facts_ignores_bullets_before_languages() {
    let text = "**Total nodes:** 934\n\n**Nodes by Kind:**\n- class: 934\n\n**Languages:**\n- rust: 2\n";
    assert_eq!(status_text_facts(text), Some((934, vec!["rust".into()])));
}

#[test]
fn status_text_facts_stops_languages_at_blank_line() {
    let text = "**Total nodes:** 7\n**Languages:**\n- rust: 2\n\n- class: 5\n";
    assert_eq!(status_text_facts(text), Some((7, vec!["rust".into()])));
}

#[test]
fn status_text_facts_stops_languages_at_next_heading() {
    let text = "**Total nodes:** 7\n**Languages:**\n- rust: 2\n**Nodes by Kind:**\n- class: 5\n";
    assert_eq!(status_text_facts(text), Some((7, vec!["rust".into()])));
}

#[test]
fn status_text_facts_stops_languages_at_exit_marker() {
    let text = "**Total nodes:** 7\n**Languages:**\n- rust: 2\n--- exit 0 ---\n- class: 5\n";
    assert_eq!(status_text_facts(text), Some((7, vec!["rust".into()])));
}

// codechi:test zut
use super::inspect_config_context::inspect_config_context;

#[test]
fn default_compact_lookahead_wraps_at_the_same_break_length_as_node() {
    assert_eq!(inspect_config_context(&"p".repeat(59), None), format!("{{ file: '{}' }}", "p".repeat(59)));
    assert_eq!(inspect_config_context(&"p".repeat(60), None), format!("{{\n  file: '{}'\n}}", "p".repeat(60)));
}

#[test]
fn wrapping_keeps_file_then_error_on_separate_lines() {
    assert_eq!(inspect_config_context(&"p".repeat(60), Some("bad")),
        format!("{{\n  file: '{}',\n  error: 'bad'\n}}", "p".repeat(60)));
}

#[test]
fn line_length_counts_utf16_not_utf8_bytes() {
    assert_eq!(inspect_config_context(&"é".repeat(59), None), format!("{{ file: '{}' }}", "é".repeat(59)));
    assert_eq!(inspect_config_context(&"😀".repeat(30), None), format!("{{\n  file: '{}'\n}}", "😀".repeat(30)));
}

// codechi:test zut
use super::inspect_config_string::inspect_config_string;

#[test]
fn quote_choice_uses_single_double_backtick_then_single_with_escapes() {
    assert_eq!(inspect_config_string("abc\""), "'abc\"'");
    assert_eq!(inspect_config_string("it's"), "\"it's\"");
    assert_eq!(inspect_config_string("'\""), "`'\"`");
    assert_eq!(inspect_config_string("'\"`"), "'\\'\"`'");
    assert_eq!(inspect_config_string("'\"${x}"), "'\\'\"${x}'");
}

#[test]
fn node_controls_use_short_escapes_or_uppercase_hex_and_unicode_stays_unicode() {
    assert_eq!(inspect_config_string("\0\u{b}\u{1f}\u{7f}\u{85}\n\t\r\u{8}\u{c}\\😀"),
        "'\\x00\\x0B\\x1F\\x7F\\x85\\n\\t\\r\\b\\f\\\\😀'");
}

#[test]
fn long_strings_split_only_at_newlines_with_property_indentation() {
    assert_eq!(inspect_config_string(&format!("{}\nb", "a".repeat(75))), format!("'{}\\n' +\n    'b'", "a".repeat(75)));
    assert_eq!(inspect_config_string(&"a".repeat(75)), format!("'{}'", "a".repeat(75)));
}

#[test]
fn default_truncation_counts_utf16_units_and_escapes_a_cut_surrogate_pair() {
    assert_eq!(inspect_config_string(&format!("{}😀", "a".repeat(9999))),
        format!("'{}\\ud83d'... 1 more character", "a".repeat(9999)));
}

// codechi:test zut
use super::unquote_c::unquote_c;

#[test]
fn decodes_all_named_escapes_and_ignores_trailing_text() {
    assert_eq!(
        unquote_c("\"\\a\\b\\t\\n\\v\\f\\r\\\"\\\\\"\tignored"),
        Some("\x07\x08\t\n\x0b\x0c\r\"\\".into())
    );
}

#[test]
fn decodes_octal_bytes_as_utf8_and_replaces_invalid_utf8() {
    assert_eq!(
        unquote_c("\"b/caf\\303\\251.ts\""),
        Some("b/café.ts".into())
    );
    assert_eq!(unquote_c("\"\\377\""), Some("�".into()));
    assert_eq!(unquote_c("\"é\\000x\""), Some("é\0x".into()));
}

#[test]
fn rejects_unquoted_unclosed_and_invalid_escapes() {
    for raw in [
        "plain",
        "\"unfinished",
        "\"bad\\q\"",
        "\"bad\\400\"",
        "\"bad\\12\"",
        "\"bad\\128\"",
        "\"bad\\",
    ] {
        assert_eq!(unquote_c(raw), None, "{raw:?}");
    }
}

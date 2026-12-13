use source_data::MAX_SOURCE_FILE_SIZE_BYTES;
use source_model::*;

#[test]
fn stamps_and_hash_input() {
    let limit = MAX_SOURCE_FILE_SIZE_BYTES;
    assert_eq!(limit, 1_048_576);
    assert_eq!(oversize_stamp(0), "ccting:oversize:0");
    assert_eq!(oversize_stamp(u64::MAX), "ccting:oversize:18446744073709551615");
    for size in [0, limit] {
        assert_eq!(indexed_hash_input(size, || "contents".into()), "contents");
    }
    assert_eq!(indexed_hash_input(limit + 1, || panic!()), "ccting:oversize:1048577");
}

#[test]
fn diagnostics() {
    let warning = size_exceeded_error("a.rs", 1_048_577);
    assert_eq!(warning.file_path.as_deref(), Some("a.rs"));
    assert_eq!(warning.code.as_deref(), Some("size_exceeded"));
    assert_eq!(warning.message, "File exceeds max size (1048577 > 1048576)");
    assert_eq!(warning.severity, shared_model::Severity::Warning);
    for budget in [0, u32::MAX] {
        let expected = format!("Parse timed out after {budget}ms");
        assert_eq!(parse_timeout_message(budget), expected);
        let result = parse_timeout_result("a.rs", budget);
        assert!(result.nodes.is_empty());
        assert_eq!(result.duration_ms, f64::from(budget));
        assert_eq!(result.errors.len(), 1);
        let error = &result.errors[0];
        assert_eq!(error.message, expected);
        assert_eq!(error.file_path.as_deref(), Some("a.rs"));
        assert_eq!(error.code.as_deref(), Some("parse_error"));
        assert_eq!(error.severity, shared_model::Severity::Error);
    }
}

#[test]
fn text_boundaries() {
    assert!(is_valid_utf8(b""));
    assert!(is_valid_utf8("\u{feff}é".as_bytes()));
    assert!(!is_valid_utf8(&[0xff]));
    assert_eq!(utf16_prefix_lossy("😀", 0), "");
    assert_eq!(utf16_prefix_lossy("😀", 1), "�");
    assert_eq!(utf16_prefix_lossy("😀", 100), "😀");
    assert_eq!(
        hash_content("é"),
        "4a99557e4033c3539de2eb65472017cad5f9557f7a0625a09f1c3f6e2ba69c4c"
    );
}

#[test]
fn budgets() {
    assert_eq!(REQUEST_PARSE_BUDGET_MS, 3000);
    assert_eq!(resolve_parse_budget_ms(5, 99_999), 5);
    assert_eq!(resolve_parse_budget_ms(5, 100_000), 10_005);
    assert_eq!(resolve_parse_budget_ms(5, usize::MAX), 20_000);
    assert_eq!(resolve_parse_budget_ms(u32::MAX, usize::MAX), u32::MAX);
    for text in [
        None,
        Some(""),
        Some(" -1"),
        Some("0"),
        Some("Inf"),
        Some("abc"),
        Some("0x"),
        Some("12ms"),
        Some("1_000"),
    ] {
        assert_eq!(resolve_parse_timeout_ms(text), 10_000);
    }
    for (text, ms) in [
        (" 1.9", 1),
        (" 2500 ", 2500),
        ("1e4", 10_000),
        ("0.5", 0),
        ("0b11", 3),
        ("0xF", 15),
        ("0o10", 8),
        ("1e22", u32::MAX),
    ] {
        assert_eq!(resolve_parse_timeout_ms(Some(text)), ms);
    }
}

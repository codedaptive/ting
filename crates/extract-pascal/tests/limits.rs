use extract_base::tree_sitter::LanguageHooks;
use extract_pascal::PascalExtractor;

// pascal-preparse.ts:74,993-994
#[test]
fn preparse_fast_path_returns_source_unchanged() {
    let input = "unit Café;\r\ninterface\r\nimplementation\r\nend.\r\n";
    assert_eq!(PascalExtractor.pre_parse(input, "unit.pas").into_owned(), input);
}

// pascal-preparse.ts:119-125,363-403,964-978
#[test]
fn preparse_keeps_utf16_offsets_after_non_ascii_comment_and_identifier() {
    let input = "// 😀 café\r\nfor var élève: Integer in Items do\r\n";
    assert_eq!(PascalExtractor.pre_parse(input, "unit.pas").into_owned(), "// 😀 café\r\nfor     élève          in Items do\r\n");
}

// pascal-preparse.ts:65,244-265: closing bracket must be within 2000 UTF-16 units.
#[test]
fn preparse_attribute_at_limit_is_blanked() {
    let attribute = format!("[{}]", "A".repeat(1998));
    let input = format!("procedure P({attribute} X: Integer);");
    let expected = format!("procedure P({} X: Integer);", " ".repeat(2000));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), expected);
}

// pascal-preparse.ts:65,244-265
#[test]
fn preparse_attribute_over_limit_is_unchanged() {
    let input = format!("procedure P([{}] X: Integer);", "A".repeat(1999));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), input);
}

// pascal-preparse.ts:67,371-403: `in` must start before the 500-unit limit.
#[test]
fn preparse_loop_type_under_limit_is_blanked() {
    let input = format!("for var X:{}in Y do", " ".repeat(498));
    let expected = format!("for     X{}in Y do", " ".repeat(499));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), expected);
}

// pascal-preparse.ts:67,371-403
#[test]
fn preparse_loop_type_at_limit_is_unchanged() {
    let input = format!("for var X:{}in Y do", " ".repeat(499));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), input);
}

// pascal-preparse.ts:76,215-235,416-426: the semicolon must be within 500 units.
#[test]
fn preparse_property_override_under_limit_is_blanked() {
    let input = format!("property X default{};", " ".repeat(492));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), " ".repeat(input.len()));
}

// pascal-preparse.ts:76,215-235,416-426
#[test]
fn preparse_property_override_at_limit_is_unchanged() {
    let input = format!("property X default{};", " ".repeat(493));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), input);
}

// pascal-preparse.ts:78,215-235,1028-1034: the header semicolon must be within 500 units.
#[test]
fn preparse_header_under_limit_blanks_following_directives() {
    let prefix = format!("procedure P{};", " ".repeat(497));
    let input = format!("{prefix} {{$IFDEF X}}var I: Integer;{{$ENDIF}}");
    let expected = format!("{prefix} {}var I: Integer;{}", " ".repeat(10), " ".repeat(8));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), expected);
}

// pascal-preparse.ts:78,215-235,1028-1034
#[test]
fn preparse_header_at_limit_leaves_following_directives() {
    let input = format!("procedure P{}; {{$IFDEF X}}var I: Integer;{{$ENDIF}}", " ".repeat(498));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), input);
}

// pascal-preparse.ts:80,892-927: the closing `end` must start within 20000 units after `record`.
#[test]
fn preparse_record_under_limit_is_rewritten() {
    let input = format!("Data: record X;{}end;", " ".repeat(19996));
    let expected = format!("Data: string{};", " ".repeat(20002));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), expected);
}

// pascal-preparse.ts:80,892-927
#[test]
fn preparse_record_at_limit_is_unchanged() {
    let input = format!("Data: record X;{}end;", " ".repeat(19997));
    assert_eq!(PascalExtractor.pre_parse(&input, "unit.pas").into_owned(), input);
}

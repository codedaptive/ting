use extract_base::tree_sitter::LanguageHooks;
use extract_pascal::PascalExtractor;

const OVERRIDES: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/overrides.pas");
const HEADERS: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/headers.pas");
const BEGINS: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/begins.pas");
const ASSEMBLER: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/assembler.pas");
const RERAISES: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/reraises.pas");
const RECORDS: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/records.pas");
const LABELS: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/labels.pas");
const ALTERNATIVES: &str = include_str!("../../extract-pascal/fixtures/fork_cases/delphi_syntax/alternatives.pas");
const DELPHI_KEEP: &str = include_str!("fixtures/delphi_keep.pas");
const FORMS: &str = include_str!("../../extract-pascal/fixtures/fork_cases/for_in_var/generic.pas");
const FOR_KEEP: &str = include_str!("fixtures/for_keep.pas");
const ATTRIBUTE_KEEP: &str = include_str!("fixtures/attribute_keep.pas");

#[test]
fn unsupported_delphi_constructs_parse_as_complete_units() {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_pascal::LANGUAGE.into()).unwrap();
    for code in [OVERRIDES, HEADERS, BEGINS, ASSEMBLER, RERAISES, RECORDS, LABELS, ALTERNATIVES, FORMS] {
        let tree = parser.parse(PascalExtractor.pre_parse(code, "unit.pas").into_owned(), None).unwrap();
        let root = tree.root_node();
        assert!(!root.has_error(), "{code}: {}", root.to_sexp());
        assert!((0..root.named_child_count()).any(|i| root.named_child(i).unwrap().kind() == "unit"));
    }
}

#[test]
fn preparse_wraps_case_alternatives() {
    assert_eq!(
        PascalExtractor.pre_parse("  1: {$IFDEF U} A(1); {$ELSE} B(2); {$ENDIF}\n", "unit.pas").into_owned(),
        "  1: begin      A(1); ;       B(2); end;    \n"
    );
}

#[test]
fn preparse_rewrites_anonymous_record() {
    assert_eq!(
        PascalExtractor.pre_parse("  Data: record X: Integer; end;\n", "unit.pas").into_owned(),
        format!("  Data: string{};\n", " ".repeat(" X: Integer; end".len()))
    );
}

#[test]
fn preparse_rewrites_packed_record_before_end() {
    assert_eq!(
        PascalExtractor.pre_parse("  Data: packed record X: Integer; end end;\n", "unit.pas").into_owned(),
        format!("  Data: string{};   end;\n", " ".repeat(" record X: Integer; ".len()))
    );
}

#[test]
fn preparse_replaces_reraise_before_end_with_statement() {
    assert_eq!(PascalExtractor.pre_parse("  else raise\n  end;\n", "unit.pas").into_owned(), "  else ;    \n  end;\n");
}

#[test]
fn preparse_leaves_supported_delphi_syntax() {
    assert_eq!(PascalExtractor.pre_parse(DELPHI_KEEP, "unit.pas").into_owned(), DELPHI_KEEP);
}

#[test]
fn preparse_blanks_loop_var_and_generic_type_across_crlf() {
    let input = "for var lItem in AList do\r\nfor var lHandle: THandle in lHandles do\r\nfor var P: TPair<string, TList<Integer>>\r\n  in D do";
    let expected = format!(
        "for     lItem in AList do\r\nfor     lHandle{}in lHandles do\r\nfor     P{}\r\n  in D do",
        " ".repeat(10),
        " ".repeat(31)
    );
    assert_eq!(PascalExtractor.pre_parse(input, "unit.pas").into_owned(), expected);
}

#[test]
fn preparse_leaves_other_for_forms() {
    assert_eq!(PascalExtractor.pre_parse(FOR_KEEP, "unit.pas").into_owned(), FOR_KEEP);
}

#[test]
fn preparse_blanks_only_parameter_attributes_across_crlf() {
    let query = "[MVCFromQueryString('q', '')]";
    let page = "[MVCFromHeader('X-Page')]";
    let input = format!("procedure Search(const {query} Query: string;\r\n  {page}\r\n  Page: Integer);");
    let expected = format!(
        "procedure Search(const {} Query: string;\r\n  {}\r\n  Page: Integer);",
        " ".repeat(query.len()),
        " ".repeat(page.len())
    );
    let output = PascalExtractor.pre_parse(&input, "unit.pas").into_owned();
    assert_eq!(output.encode_utf16().count(), input.encode_utf16().count());
    assert_eq!(output, expected);
}

#[test]
fn preparse_leaves_brackets_outside_parameters() {
    assert_eq!(PascalExtractor.pre_parse(ATTRIBUTE_KEEP, "unit.pas").into_owned(), ATTRIBUTE_KEEP);
}

#[test]
fn preparse_preserves_utf16_length_and_line_break_positions() {
    let cases = [OVERRIDES, HEADERS, BEGINS, ASSEMBLER, RERAISES, RECORDS, LABELS, ALTERNATIVES,
        DELPHI_KEEP, FORMS, FOR_KEEP, ATTRIBUTE_KEEP,
        "  1: {$IFDEF U} A(1); {$ELSE} B(2); {$ENDIF}\n", "  Data: record X: Integer; end;\n",
        "  Data: packed record X: Integer; end end;\n", "  else raise\n  end;\n",
        "for var lItem in AList do\r\nfor var lHandle: THandle in lHandles do\r\nfor var P: TPair<string, TList<Integer>>\r\n  in D do",
        "procedure Search(const [MVCFromQueryString('q', '')] Query: string;\r\n  [MVCFromHeader('X-Page')]\r\n  Page: Integer);"];
    for code in cases {
        for input in [code.to_owned(), code.replace('\n', "\r\n")] {
            let original: Vec<u16> = input.encode_utf16().collect();
            let output: Vec<u16> = PascalExtractor.pre_parse(&input, "unit.pas").into_owned().encode_utf16().collect();
            assert_eq!(output.len(), original.len());
            let breaks = |s: &[u16]| {
                s.iter().enumerate().filter(|(_, c)| **c == 10 || **c == 13).map(|(i, c)| (i, *c)).collect::<Vec<_>>()
            };
            assert_eq!(breaks(&output), breaks(&original));
        }
    }
}

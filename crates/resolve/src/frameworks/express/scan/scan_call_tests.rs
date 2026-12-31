// codechi:test zut
use super::scan_call::scan_call;

// Fork express.ts:379-419.
#[test]
fn zut_blanks_multibyte_string_and_regex_bodies_byte_for_byte() {
    let call = scan_call("f('héllo', /é/, '日本')", 1).unwrap();
    assert_eq!(call.close, 26);
    assert_eq!(call.structure, "('      ', /  /, '      ')");
    assert_eq!(call.structure.len(), 26);
}

// Fork express.ts:379-419.
#[test]
fn zut_keeps_nesting_and_blanks_escaped_quotes_and_regex_classes() {
    let call = scan_call("f(g('\\')'), /[)]/)", 1).unwrap();
    assert_eq!(call.close, 17);
    assert_eq!(call.structure, "(g('   '), /   /)");
}

// Fork express.ts:384-389.
#[test]
fn zut_unclosed_quote_on_line_is_jsx_text() {
    let call = scan_call("f(<p>Don't</p>)", 1).unwrap();
    assert_eq!(call.close, 14);
    assert_eq!(call.structure, "(<p>Don't</p>)");
}

// Fork express.ts:384-401.
#[test]
fn zut_single_and_double_quotes_do_not_blank_across_newlines() {
    let call = scan_call("f('open\nnext)", 1).unwrap();
    assert_eq!(call.close, 12);
    assert_eq!(call.structure, "('open\nnext)");
    let call = scan_call("f(\"open\nnext)", 1).unwrap();
    assert_eq!(call.close, 12);
    assert_eq!(call.structure, "(\"open\nnext)");
}

// Fork express.ts:390-401.
#[test]
fn zut_backticks_blank_across_lines_but_preserve_newlines() {
    let call = scan_call("f(`a\nb`)", 1).unwrap();
    assert_eq!(call.close, 7);
    assert_eq!(call.structure, "(` \n `)");
}

// Fork express.ts:403-419.
#[test]
fn zut_division_is_not_blanked_and_unclosed_call_is_none() {
    let call = scan_call("f(x / y)", 1).unwrap();
    assert_eq!(call.close, 7);
    assert_eq!(call.structure, "(x / y)");
    assert!(scan_call("f(g(x)", 1).is_none());
}

// codechi:test zut
//! String contents blanked, regex literals left alone.

use super::blank_string_contents;

fn blank(text: &str) -> String {
    blank_string_contents(text, None)
}

#[test]
fn contents_go_and_quotes_stay() {
    assert_eq!(blank("f(\"ab\", 'c', `d`)"), "f(\"  \", ' ', ` `)");
}

#[test]
fn an_escape_is_blanked_with_the_byte_it_escapes() {
    assert_eq!(blank(r#""a\"b" x"#), "\"    \" x");
}

#[test]
fn a_string_ends_at_a_newline_but_a_template_spans_lines() {
    assert_eq!(blank("\"ab\ncd"), "\"  \ncd");
    assert_eq!(blank("`ab\ncd` e"), "`  \n  ` e");
}

#[test]
fn an_unterminated_string_runs_to_the_line_end() {
    assert_eq!(blank("x = 'abc"), "x = '   ");
}

#[test]
fn length_is_kept_with_multibyte_contents() {
    let text = "a \"é🚀\" b";
    assert_eq!(blank(text), "a \"      \" b");
    assert_eq!(blank(text).len(), text.len());
}

#[test]
fn a_quote_inside_a_regex_literal_is_data() {
    let mut found = Vec::new();
    let text = "x = /a\"b/.test(s); y = \"c\"";
    let out = blank_string_contents(text, Some(&mut found));
    assert_eq!(out, "x = /a\"b/.test(s); y = \" \"");
    assert_eq!(found, vec![4, 8]);
}

#[test]
fn a_slash_after_an_operand_divides() {
    let mut found = Vec::new();
    let out = blank_string_contents("a / b / 'c'", Some(&mut found));
    assert_eq!(out, "a / b / ' '");
    assert!(found.is_empty());
}

#[test]
fn a_slash_inside_a_regex_class_does_not_close_it() {
    let mut found = Vec::new();
    blank_string_contents("x = /[/]a/", Some(&mut found));
    assert_eq!(found, vec![4, 9]);
}

#[test]
fn a_regex_that_never_closes_on_its_line_is_not_one() {
    let mut found = Vec::new();
    let out = blank_string_contents("x = /ab\n'c'", Some(&mut found));
    assert_eq!(out, "x = /ab\n' '");
    assert!(found.is_empty());
}

#[test]
fn a_regex_window_cut_inside_a_multibyte_character_is_not_a_panic() {
    // 31 ASCII bytes then a 2-byte character put the 32-byte window's start inside it.
    let text = format!("é{} / 'x'", "a".repeat(30));
    assert_eq!(
        blank_string_contents(&text, None),
        format!("é{} / ' '", "a".repeat(30))
    );
}

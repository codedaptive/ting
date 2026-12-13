use strip_comments_rust::blank_rust_code;

fn spaces(n: usize) -> String {
    " ".repeat(n)
}

#[test]
fn comments_are_blanked_with_their_newlines_kept() {
    let src = "a // use x;\nb /* c /* d */ e */ f";
    let out = blank_rust_code(src);
    assert_eq!(out.len(), src.len());
    assert_eq!(out, format!("a{}\nb{} f", spaces(10), spaces(18)));
}

#[test]
fn string_and_raw_string_contents_are_blanked_but_their_quotes_stay() {
    assert_eq!(blank_rust_code(r#"x("a\"b{")"#), r#"x("     ")"#);
    assert_eq!(
        blank_rust_code("r##\"use \"# x;\"## y"),
        format!("r##\"{}\"## y", spaces(9))
    );
    assert_eq!(blank_rust_code(r#"let s = "🦀Я"; f();"#), r#"let s = "      "; f();"#);
    assert_eq!(blank_rust_code("br\"{\" c\"}\""), "br\" \" c\" \"");
}

#[test]
fn character_literals_are_blanked_and_lifetimes_kept() {
    assert_eq!(blank_rust_code("f('{', '\\'', 'a)"), "f(' ', '  ', 'a)");
    assert_eq!(blank_rust_code("fn f<'a>(x: &'a u8) {}"), "fn f<'a>(x: &'a u8) {}");
    assert_eq!(blank_rust_code("'é' x"), "'  ' x");
}

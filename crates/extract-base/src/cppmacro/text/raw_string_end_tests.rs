// codechi:test rit
use super::raw_string_end;
use ::source_files::js::js_view;

fn any(_: &[u8]) -> bool {
    true
}

fn short(d: &[u8]) -> bool {
    d.len() <= 2
}

fn end(text: &str, delimiter_ok: fn(&[u8]) -> bool) -> Option<usize> {
    let units: Vec<u16> = text.encode_utf16().collect();
    raw_string_end(&units, &js_view(&units), text.find('"').unwrap_or(0), delimiter_ok)
}

#[test]
fn skips_to_the_matching_delimiter() {
    assert_eq!(end(r#"R"x(a)" })x" + 1"#, any), Some(12));
    assert_eq!(end(r#"R"(})" ;"#, any), Some(6));
    // Never closed: to the end.
    assert_eq!(end(r#"R"x(a"#, any), Some(5));
}

#[test]
fn is_none_without_a_paren_or_for_a_refused_delimiter() {
    assert_eq!(end(r#"R"abc"#, any), None);
    assert_eq!(end(r#"R"abc(x)abc""#, short), None);
}

#[test]
fn a_non_ascii_delimiter_matches_only_itself() {
    // `é` and `ü` share a view byte; the close is looked for in the units.
    assert_eq!(end("R\"é(a)ü\" b)é\"", any), Some(13));
}

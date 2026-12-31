// codechi:test rit
use crate::name_match::ExactNameMemo;
use super::ref_line::ref_line;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn read(source: Option<&str>, line: u32, column: u32) -> Option<(String, usize)> {
    let mut ctx = MemoryContext::default();
    if let Some(source) = source {
        ctx.add_file("a.js", source);
    }
    let mut r = uref("caller", "f", EdgeKind::Calls.into(), "a.js", Language::Javascript, line);
    r.column = column;
    ref_line(&r, &ctx, &ExactNameMemo::default())
}

/// The reference's 1-based line, without the `\r` of a CRLF ending.
#[test]
fn reads_the_line_without_its_carriage_return() {
    assert_eq!(read(Some("first\r\n  f(x)\r\nlast"), 2, 2), Some(("  f(x)".to_owned(), 2)));
}

/// The column counts UTF-16 units: `😀` is two units and four bytes, `é` one unit and two bytes.
#[test]
fn column_is_converted_from_utf16_units_to_bytes() {
    assert_eq!(read(Some("é😀 f(x)"), 1, 4), Some(("é😀 f(x)".to_owned(), 7)));
}

/// Fork name-matcher.ts:4542-4544: no file, line 0 or a line past the end gives nothing.
#[test]
fn missing_lines_give_none() {
    assert_eq!(read(None, 1, 0), None);
    assert_eq!(read(Some("f(x)"), 0, 0), None);
    assert_eq!(read(Some("f(x)\n"), 3, 0), None);
}

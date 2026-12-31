// codechi:test rit
//! Each expected value is what `/^\s*end\s*$/` gives in JavaScript.

use super::is_dfm_end;
use ::source_files::js::js_view;

fn ends(line: &str) -> bool {
    is_dfm_end(&js_view(&line.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn end_alone_with_any_javascript_whitespace() {
    assert!(ends("end"));
    assert!(ends("    end\r"));
    assert!(ends("\u{feff}end\u{a0}"));
}

#[test]
fn anything_else_on_the_line_is_not_an_end() {
    assert!(!ends("end>"));
    assert!(!ends("ends"));
    assert!(!ends("End"));
    assert!(!ends("x end"));
    assert!(!ends(""));
}

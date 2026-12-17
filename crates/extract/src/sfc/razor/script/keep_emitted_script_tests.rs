// codechi:test zut
//! Fork `keepEmittedScript` cases.
use super::keep_emitted_script::keep_emitted_script;

#[test]
fn keeps_text_and_line_emissions_only() {
    let s = "var a; <text>show();</text> @:done();\n var b;";
    let mut out: Vec<u16> = s.encode_utf16().collect();
    keep_emitted_script(s.as_bytes(), &mut out, 0, s.len());
    let text = String::from_utf16(&out).unwrap();
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>().join(" "),
        "show(); done();"
    );
}
#[test]
fn unclosed_text_is_blank() {
    let s = "x <text>show();";
    let mut out: Vec<u16> = s.encode_utf16().collect();
    keep_emitted_script(s.as_bytes(), &mut out, 0, s.len());
    assert!(out.iter().all(|c| *c == 32));
}

// codechi:test rit
//! Each expected value is what `/^\s*(On\w+)\s*=\s*(\w+)\s*$/` gives in JavaScript.

use super::dfm_event;
use ::source_files::js::js_view;

fn handler(line: &str) -> Option<String> {
    let view = js_view(&line.encode_utf16().collect::<Vec<u16>>());
    dfm_event(&view).map(|range| String::from_utf8_lossy(&view[range]).into_owned())
}

#[test]
fn reads_the_handler_with_any_spacing() {
    assert_eq!(handler("    OnClick = Button1Click").as_deref(), Some("Button1Click"));
    assert_eq!(handler("OnCreate=FormCreate").as_deref(), Some("FormCreate"));
    assert_eq!(handler("  OnKeyPress = edtKeyPress \r").as_deref(), Some("edtKeyPress"));
}

#[test]
fn needs_an_event_name_after_on() {
    assert_eq!(handler("On = Go"), None);
    assert_eq!(handler("on Click = Go"), None);
    assert_eq!(handler("Caption = Go"), None);
}

#[test]
fn only_whitespace_may_follow_the_handler() {
    assert_eq!(handler("OnClick = Go;"), None);
    assert_eq!(handler("OnClick = 'Go'"), None);
    assert_eq!(handler("OnClick = Form.Go"), None);
    assert_eq!(handler("OnClick ="), None);
}

#[test]
fn javascript_spaces_count_and_word_units_are_ascii() {
    assert_eq!(handler("\u{feff}OnClick\u{2003}=\u{a0}Go\u{feff}").as_deref(), Some("Go"));
    assert_eq!(handler("OnClick = G\u{f6}"), None);
}

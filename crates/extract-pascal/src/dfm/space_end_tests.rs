// codechi:test rit
use super::space_end;
use ::source_files::js::js_view;

fn view(text: &str) -> Vec<u8> {
    js_view(&text.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn skips_ascii_and_javascript_unicode_spaces() {
    // `\t`, `\r`, U+FEFF and U+3000 are JavaScript `\s`; each is one UTF-16 unit.
    assert_eq!(space_end(&view(" \t\r\u{feff}\u{3000}x"), 0), 5);
}

#[test]
fn stops_at_once_on_a_non_space_and_runs_to_the_end_of_all_spaces() {
    assert_eq!(space_end(&view("a  b"), 0), 0);
    assert_eq!(space_end(&view("a  b"), 1), 3);
    assert_eq!(space_end(&view("a  "), 1), 3);
}

#[test]
fn next_line_is_not_javascript_space() {
    assert_eq!(space_end(&view("\u{85}x"), 0), 0);
}

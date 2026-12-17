// codechi:test rit
//! Each expected value is what `/^\s*(object|inherited|inline)\s+(\w+)\s*:\s*(\w+)/` gives in JavaScript.

use super::dfm_object;
use ::source_files::js::js_view;

fn names(line: &str) -> Option<(String, String)> {
    let view = js_view(&line.encode_utf16().collect::<Vec<u16>>());
    let (name, type_name) = dfm_object(&view)?;
    Some((String::from_utf8_lossy(&view[name]).into_owned(), String::from_utf8_lossy(&view[type_name]).into_owned()))
}

fn pair(name: &str, type_name: &str) -> Option<(String, String)> {
    Some((name.to_string(), type_name.to_string()))
}

#[test]
fn reads_each_keyword() {
    assert_eq!(names("object Form1: TForm1"), pair("Form1", "TForm1"));
    assert_eq!(names("  inherited Form1 : TForm1"), pair("Form1", "TForm1"));
    assert_eq!(names("\tinline Frame1:TFrame"), pair("Frame1", "TFrame"));
}

#[test]
fn anything_may_follow_the_type_name() {
    assert_eq!(names("object Form1: TForm1 [0]\r"), pair("Form1", "TForm1"));
    assert_eq!(names("object Btn: TButton.X"), pair("Btn", "TButton"));
}

#[test]
fn needs_space_after_the_keyword_a_name_a_colon_and_a_type() {
    assert_eq!(names("objectForm1: TForm1"), None);
    assert_eq!(names("object : TForm1"), None);
    assert_eq!(names("object Form1 TForm1"), None);
    assert_eq!(names("object Form1: "), None);
    assert_eq!(names("Object Form1: TForm1"), None);
    assert_eq!(names("x object Form1: TForm1"), None);
}

#[test]
fn word_units_are_ascii_and_spaces_include_javascripts() {
    assert_eq!(names("\u{feff}object\u{a0}F: T"), pair("F", "T"));
    assert_eq!(names("object F\u{e9}: T"), None);
}

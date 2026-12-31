// codechi:test zut
//! Fork `csharpPastAttributes` (`name-matcher.ts:8162-8185`).

use super::csharp_past_attributes::csharp_past_attributes;

fn rest(text: &str) -> &str {
    &text[csharp_past_attributes(text, 0)..]
}

#[test]
fn csharp_past_attribute_lists_and_trivia_between_them() {
    let text = "[Serializable]\n// note\n#if DEBUG\n[Doc(\"a ] b\"), Flag('[')] /* c */ [Nested(new[] { 1 })]\n\
                public class X {}";
    assert_eq!(rest(text), "public class X {}");
}

#[test]
fn csharp_verbatim_string_in_an_attribute_hides_its_brackets() {
    assert_eq!(rest("[Doc(@\"x \"\"]\"\" y\")] class X {}"), "class X {}");
}

#[test]
fn csharp_no_attribute_stops_past_leading_space() {
    assert_eq!(rest("  class X {}"), "class X {}");
}

#[test]
fn csharp_attribute_list_that_never_closes_stops_where_it_opens() {
    assert_eq!(rest("[A] [B(1)\nclass X {}"), "[B(1)\nclass X {}");
}

#[test]
fn csharp_byte_order_mark_is_trivia_before_an_attribute() {
    assert_eq!(rest("\u{feff}[Serializable]\nclass X {}"), "class X {}");
}

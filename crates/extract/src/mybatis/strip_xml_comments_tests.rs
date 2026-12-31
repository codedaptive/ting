// codechi:test zut
use super::strip_xml_comments;

fn strip(text: &str) -> String {
    String::from_utf16_lossy(&strip_xml_comments(&text.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_a_comment_keeping_its_newlines_and_length() {
    let text = "a<!-- x\r\ny -->b";
    let out = strip(text);
    // `<!-- x\r` is seven units, `y -->` five; the `\r` is blanked too.
    assert_eq!(out, format!("a{}\n{}b", " ".repeat(7), " ".repeat(5)));
    assert_eq!(out.encode_utf16().count(), text.encode_utf16().count());
}

#[test]
fn an_unterminated_comment_runs_to_the_end() {
    assert_eq!(strip("ok<!-- <select id=\"after\">"), format!("ok{}", " ".repeat(24)));
}

#[test]
fn comment_markers_inside_cdata_are_data() {
    let text = "<![CDATA[<!--]]><select/><![CDATA[-->]]>";
    assert_eq!(strip(text), text);
}

#[test]
fn an_unclosed_cdata_keeps_the_rest() {
    let text = "<![CDATA[ <!-- x -->";
    assert_eq!(strip(text), text);
}

#[test]
fn non_ascii_units_in_a_comment_become_one_space_each() {
    // U+1F600 is two UTF-16 units, so two spaces.
    assert_eq!(strip("<!--\u{1F600}-->"), " ".repeat(9));
}

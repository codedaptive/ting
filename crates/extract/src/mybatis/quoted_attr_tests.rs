// codechi:test zut
use super::quoted_attr;

fn attr(attrs: &str, name: &str) -> Option<String> {
    quoted_attr(&attrs.encode_utf16().collect::<Vec<u16>>(), name)
}

#[test]
fn reads_either_quote_style_with_spaces_around_the_equals() {
    assert_eq!(attr(r#" id="getById""#, "id").as_deref(), Some("getById"));
    assert_eq!(attr(" id='getById'", "id").as_deref(), Some("getById"));
    assert_eq!(attr(" namespace = \"a.B\"", "namespace").as_deref(), Some("a.B"));
    assert_eq!(attr("\n id\t=\n'w'", "id").as_deref(), Some("w"));
}

#[test]
fn the_name_is_a_whole_word_and_the_first_match_counts() {
    assert_eq!(attr(r#" xid="a" id="b""#, "id").as_deref(), Some("b"));
    assert_eq!(attr(r#" data-id="a" id="b""#, "id").as_deref(), Some("a"), "`\\b` holds after `-`");
    assert_eq!(attr(r#" id="a" id="b""#, "id").as_deref(), Some("a"));
}

#[test]
fn mismatched_quotes_and_empty_values_do_not_match() {
    assert_eq!(attr(r#" id="a'"#, "id"), None);
    assert_eq!(attr(r#" id="""#, "id"), None);
    assert_eq!(attr(" id=a", "id"), None);
}

#[test]
fn keeps_non_ascii_values() {
    assert_eq!(attr(" id=\"r\u{e9}sum\u{e9}\u{1F600}\"", "id").as_deref(), Some("r\u{e9}sum\u{e9}\u{1F600}"));
}

#[test]
fn reads_every_attribute_the_extractor_uses() {
    let attrs = r#" namespace="n" id="i" resultType="r" parameterType="p" databaseId="d""#;
    for (name, want) in [("namespace", "n"), ("id", "i"), ("resultType", "r"), ("parameterType", "p"), ("databaseId", "d")] {
        assert_eq!(attr(attrs, name).as_deref(), Some(want), "{name}");
    }
    assert_eq!(attr(r#" other="x""#, "other"), None, "a name the extractor does not read");
}

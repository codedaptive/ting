// codechi:test rit
use super::parse_open_tag;
use ::source_files::js::js_view;

fn parse(src: &str) -> (String, Vec<(String, Option<String>)>, usize, bool) {
    let units: Vec<u16> = src.encode_utf16().collect();
    let view = js_view(&units);
    let tag = parse_open_tag(&units, &view, 0, units.len());
    let attrs = tag
        .attrs
        .into_iter()
        .map(|a| (a.name, a.value.map(|r| String::from_utf16_lossy(&units[r]))))
        .collect();
    (tag.name, attrs, tag.close, tag.self_closing)
}

fn attr(name: &str, value: Option<&str>) -> (String, Option<String>) {
    (name.to_string(), value.map(str::to_string))
}

#[test]
fn reads_quoted_bare_and_valueless_attributes() {
    let (name, attrs, close, self_closing) = parse(r#"<li v-for="x in xs" :key = 'x.id' v-pre data-n=3>rest"#);
    assert_eq!((name.as_str(), close, self_closing), ("li", 49, false));
    let want = [attr("v-for", Some("x in xs")), attr(":key", Some("x.id")), attr("v-pre", None), attr("data-n", Some("3"))];
    assert_eq!(attrs, want);
}

#[test]
fn a_gt_inside_quotes_does_not_end_the_tag_and_self_closing_is_seen() {
    let (_, attrs, close, self_closing) = parse(r#"<Comp :a="x > 1" />"#);
    assert_eq!((attrs, close, self_closing), (vec![attr(":a", Some("x > 1"))], 19, true));
}

#[test]
fn stray_characters_are_passed_over_and_an_unended_tag_ends_at_the_end() {
    let (name, attrs, close, _) = parse(r#"<p / ="v" a"#);
    assert_eq!((name.as_str(), close), ("p", 11));
    assert_eq!(attrs, [attr("v", None), attr("a", None)]);
}

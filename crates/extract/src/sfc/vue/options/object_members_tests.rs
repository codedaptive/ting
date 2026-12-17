// codechi:test rit
use super::object_members;
use ::source_files::js::js_view;

fn members(text: &str) -> Vec<(String, String, bool)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let view = js_view(&units);
    object_members(&units, &view, 0)
        .into_iter()
        .map(|m| (m.name, String::from_utf16_lossy(&units[m.value_at..m.end]), m.shorthand))
        .collect()
}

#[test]
fn names_each_member_with_its_value() {
    let got = members("{ name: 'Login', /* c */ data() { return {} }, // x\n 'a-b': x => x, [K]() {}, ...spread, z }");
    let want = [
        ("name", " 'Login'", false),
        ("data", "() { return {} }", true),
        ("a-b", " x => x", false),
        ("z", " ", false),
    ];
    assert_eq!(got, want.map(|(n, v, s)| (n.to_string(), v.to_string(), s)));
}

#[test]
fn an_unclosed_object_has_no_members_and_a_broken_value_ends_the_list() {
    assert!(members("{ a: 1").is_empty());
    // The head ends a quoted key at its first quote, escaped or not; what follows reads as an unclosed string.
    assert_eq!(members(r"{ x: 1, 'a\'b': 1, y: 2 }").len(), 1);
}

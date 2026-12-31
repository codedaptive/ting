// codechi:test zut
use super::format_refusal::format_refusal;

#[test]
fn format_refusal_names_the_string_given_or_none() {
    let rows = [
        (Some("xml"), "✗ format must be text or json, got \"xml\""),
        (Some(""), "✗ format must be text or json, got \"\""),
        (None, "✗ format must be text or json."),
    ];
    for (got, expected) in rows {
        assert_eq!(format_refusal(got), expected, "{got:?}");
    }
}

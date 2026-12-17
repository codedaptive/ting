// codechi:test zut
use super::go_split_top_level;

#[test]
fn splits_outside_brackets_only() {
    // Fork name-matcher.ts:27809-27825.
    let rows: [(&str, &str, &[&str]); 4] = [
        ("a, f(b, c), d", ",", &["a", " f(b, c)", " d"]),
        ("lo:hi", ":", &["lo", "hi"]),
        ("m[a:b]", ":", &["m[a:b]"]),
        ("", ",", &[""]),
    ];
    for (text, seps, want) in rows {
        assert_eq!(go_split_top_level(text, seps), want, "{text:?}");
    }
}

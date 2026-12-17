// codechi:test zut
use super::go_type_text_end;

#[test]
fn ends_after_the_type_or_finds_none() {
    // Fork name-matcher.ts:27776-27807.
    let rows = [
        ("[]*model.Item rest", Some(13)),
        ("map[string]T x", Some(12)),
        ("pkg.T[int]", Some(10)),
        ("struct{ a int } x", Some(15)),
        (" interface{}", Some(12)),
        ("  *T", Some(4)),
        ("pkg . T y", Some(7)),
        ("s[1:2]", Some(1)),
        ("func()", None),
        ("chan int", None),
        ("range x", None),
        ("[3", None),
        ("123", None),
    ];
    for (s, want) in rows {
        assert_eq!(go_type_text_end(s, 0), want, "{s:?}");
    }
}

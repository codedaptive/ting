// codechi:test zut
use super::go_normalize_type;

#[test]
fn collapses_whitespace() {
    // Fork name-matcher.ts:27628-27631.
    let rows = [
        ("map[string] * model . Item", "map[string]*model.Item"),
        ("  []  *Item ", "[]*Item"),
        ("chan   int", "chan int"),
        ("func(a \n int)", "func(a int)"),
    ];
    for (text, want) in rows {
        assert_eq!(go_normalize_type(text), want, "{text:?}");
    }
}

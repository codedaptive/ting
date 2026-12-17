// codechi:test zut
use super::find_word;

#[test]
fn zut_find_word() {
    let rows = [
        ("Hasher(0, Item)", "hasher", 0, Some(0)),
        ("THasher", "hasher", 0, None),
        ("x HASHER_y hasher", "hasher", 0, Some(11)),
        ("a a", "a", 1, Some(2)),
        ("short", "longer than the text", 0, None),
        ("anything", "", 0, None),
    ];
    for (text, lower, from, expected) in rows {
        assert_eq!(find_word(text, lower, from), expected, "{text} / {lower}");
    }
}

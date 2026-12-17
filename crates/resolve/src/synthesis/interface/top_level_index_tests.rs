// codechi:test zut
//! `top_level_index` (4fdda779, override-parameters.ts:353-374).

use super::top_level_index::top_level_index;

#[test]
fn top_level_index_skips_brackets_type_arguments_and_literals() {
    for (text, expected) in [
        ("a, b", Some(1)),
        ("Dictionary<string, int> map, int x", Some(27)),
        ("Func<int, bool> f", None),
        ("f(a, b), c", Some(7)),
        ("[A(1, 2)] int a, int b", Some(15)),
        ("\"a,b\", c", Some(5)),
        ("',', c", Some(3)),
        ("a < b, c", Some(5)),
        ("x<<y, z", Some(4)),
        ("Func<int, int> f = x => x, int y", Some(25)),
        ("", None),
    ] {
        let bytes = text.as_bytes();
        assert_eq!(
            top_level_index(bytes, |i| bytes[i] == b','),
            expected,
            "{text}"
        );
    }
}

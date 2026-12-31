// codechi:test zut
use super::strip_generic_args;

#[test]
fn zut_strip_generic_args() {
    let rows = [("TList<T>.TEnum", "TList.TEnum"), ("TDict<K, V>", "TDict"), ("TFoo", "TFoo")];
    for (text, expected) in rows {
        assert_eq!(strip_generic_args(text), expected, "{text}");
    }
}

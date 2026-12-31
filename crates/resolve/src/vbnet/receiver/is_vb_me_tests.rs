// codechi:test zut
use super::is_vb_me;

// Fork vbnet-receivers.ts:1162, 1461, 1509, 1661: `/^(?:Me|MyClass|MyBase)$/i`.
#[test]
fn zut_is_vb_me() {
    for (name, expected) in [("Me", true), ("myclass", true), ("MYBASE", true), ("Mee", false), ("MyBase2", false), ("x", false)] {
        assert_eq!(is_vb_me(name), expected, "{name}");
    }
}

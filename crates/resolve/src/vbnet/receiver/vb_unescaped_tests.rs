// codechi:test zut
use super::vb_unescaped;

// Fork vbnet-receivers.ts:1481-1484: `/^\[(.*)\]$/` drops one pair of brackets around the whole name.
#[test]
fn zut_vb_unescaped() {
    for (name, expected) in [("[Default]", "Default"), ("Default", "Default"), ("[x", "[x"), ("x]", "x]"), ("[]", "")] {
        assert_eq!(vb_unescaped(name), expected, "{name}");
    }
}

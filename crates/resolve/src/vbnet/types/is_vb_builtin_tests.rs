// codechi:test zit
use super::{is_vb_builtin, VbType};

// Fork vbnet-receivers.ts:110-112.
#[test]
fn zut_is_vb_builtin_for_builtins_not_arrays() {
    let rows = [
        ("Integer", false, true),
        ("Int64", false, true),
        ("string", false, true),
        ("Integer", true, false),
        ("Foo", false, false),
    ];
    for (name, array, want) in rows {
        let t = VbType { name: name.to_string(), array, ..VbType::default() };
        assert_eq!(is_vb_builtin(&t), want, "{name} {array}");
    }
}

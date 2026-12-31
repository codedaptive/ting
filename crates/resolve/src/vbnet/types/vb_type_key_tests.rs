// codechi:test zit
use super::{vb_type_key, VbType};

// Fork vbnet-receivers.ts:104-108.
#[test]
fn zut_vb_type_key_uses_keyword_or_lowercased_name() {
    let rows = [
        ("Int32", false, "integer"),
        ("Integer", false, "integer"),
        ("DateTime", true, "date[]"),
        ("String", true, "string[]"),
        ("MyType", false, "mytype"),
    ];
    for (name, array, want) in rows {
        let t = VbType { name: name.to_string(), array, ..VbType::default() };
        assert_eq!(vb_type_key(&t), want, "{name} {array}");
    }
}

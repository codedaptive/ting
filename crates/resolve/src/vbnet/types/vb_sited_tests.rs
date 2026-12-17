// codechi:test zit
use super::{vb_sited, VbType};

// Fork vbnet-receivers.ts:171-174.
#[test]
fn zut_vb_sited_sites_type_and_its_arguments() {
    let foo = VbType { name: "Foo".to_string(), ..VbType::default() };
    let list = VbType { name: "List".to_string(), args: Some(vec![foo.clone()]), ..VbType::default() };
    let sited_foo = VbType { file: Some("a.vb".to_string()), line: Some(3), ..foo };
    let want = VbType {
        file: Some("a.vb".to_string()),
        line: Some(3),
        args: Some(vec![sited_foo]),
        ..list.clone()
    };
    assert_eq!(vb_sited(Some(list), "a.vb", 3), Some(want));
    assert_eq!(vb_sited(None, "a.vb", 3), None);
}

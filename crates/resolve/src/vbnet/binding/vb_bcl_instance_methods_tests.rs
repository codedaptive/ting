// codechi:test zit
use super::vb_bcl_instance_methods;
use crate::vbnet::types::VbType;

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

// Fork vbnet-receivers.ts:1249-1280.
#[test]
fn zut_vb_bcl_instance_methods_knows_everyday_types() {
    let qualified = VbType { qualifier: Some(vec!["system".to_string()]), ..named("String") };
    let array = VbType { array: true, ..named("String") };
    // (type, method, Some(has it) when the table knows the type)
    let rows = [
        (named("String"), "substring", Some(true)),
        (named("string"), "tostring", Some(true)),
        (named("String"), "add", Some(false)),
        (qualified, "trim", Some(true)),
        (named("StringBuilder"), "appendline", Some(true)),
        (named("StringBuilder"), "gethashcode", Some(true)),
        (named("List"), "sort", Some(true)),
        (named("List"), "join", Some(false)),
        (named("Dictionary"), "trygetvalue", Some(true)),
        (named("HashSet"), "unionwith", Some(true)),
        (named("HashSet"), "gettype", Some(true)),
        (array, "getlength", Some(true)),
        (VbType { array: true, ..named("Foo") }, "substring", Some(false)),
        (VbType { array: true, ..named("Foo") }, "equals", Some(true)),
        (named("Int32"), "tostring", None),
        (named("Foo"), "tostring", None),
    ];
    for (t, method, want) in rows {
        assert_eq!(vb_bcl_instance_methods(&t).map(|m| m.contains(&method)), want, "{} {method}", t.name);
    }
}

// codechi:test zit
use super::vb_may_extend;
use crate::vbnet::types::VbType;

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

fn array(name: &str) -> VbType {
    VbType { array: true, ..named(name) }
}

// Fork vbnet-receivers.ts:1282-1296.
#[test]
fn zut_vb_may_extend_allows_unchecked_conversions() {
    // (t, open, param, may extend)
    let rows = [
        (named("Foo"), false, named("Object"), true),
        (array("Foo"), false, named("object"), true),
        (array("Foo"), false, named("IEnumerable"), true),
        (array("Foo"), false, named("ireadonlylist"), true),
        (array("Foo"), true, named("Bar"), false),
        (named("Foo"), true, array("Bar"), false),
        (named("Foo"), true, named("String"), false),
        (named("Foo"), true, named("Int32"), false),
        (named("String"), false, named("IComparable"), true),
        (named("Integer"), true, named("Iterator"), false),
        (named("String"), true, named("Foo"), false),
        (named("Foo"), true, named("Bar"), true),
        (named("Foo"), false, named("Bar"), false),
        (array("Foo"), true, array("Bar"), true),
    ];
    for (t, open, param, want) in rows {
        assert_eq!(vb_may_extend(&t, open, &param), want, "{} {open} {}", t.name, param.name);
    }
}

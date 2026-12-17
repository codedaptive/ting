// codechi:test zit
use super::{vb_element_type, VbType};

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

fn generic(name: &str, args: &[&str]) -> VbType {
    VbType { args: Some(args.iter().map(|a| named(a)).collect()), ..named(name) }
}

// Fork vbnet-receivers.ts:63-70.
#[test]
fn zut_vb_element_type_reads_arrays_and_collections() {
    let rows = [
        (VbType { array: true, ..named("Foo") }, Some(named("Foo"))),
        (generic("List", &["Foo"]), Some(named("Foo"))),
        (generic("ienumerable", &["Bar"]), Some(named("Bar"))),
        (generic("BlockingCollection", &["Bar"]), Some(named("Bar"))),
        (generic("Dictionary", &["Foo"]), None),
        (generic("List", &["?"]), None),
        (generic("List", &["A", "B"]), None),
        (named("List"), None),
    ];
    for (t, want) in rows {
        assert_eq!(vb_element_type(&t), want, "{t:?}");
    }
}

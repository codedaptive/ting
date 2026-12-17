// codechi:test zit
use std::collections::HashMap;

use super::{vb_substitute, VbType};

fn named(name: &str) -> VbType {
    VbType { name: name.to_string(), ..VbType::default() }
}

// Fork vbnet-receivers.ts:562-565.
#[test]
fn zut_vb_substitute_replaces_bare_type_parameters() {
    let args = HashMap::from([("t".to_string(), named("Foo"))]);
    let array_t = VbType { array: true, ..named("T") };
    let qualified_t = VbType { qualifier: Some(vec!["a".to_string()]), ..named("T") };
    let rows = [
        (named("T"), named("Foo")),
        (named("t"), named("Foo")),
        (array_t.clone(), array_t),
        (qualified_t.clone(), qualified_t),
        (named("U"), named("U")),
    ];
    for (t, want) in rows {
        assert_eq!(vb_substitute(&t, &args), want, "{t:?}");
    }
}

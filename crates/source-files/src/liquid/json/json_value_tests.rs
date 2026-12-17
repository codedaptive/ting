// codechi:test zit
use super::{JsonKind, JsonValue};

#[test]
fn a_value_carries_its_offset() {
    let value = JsonValue { offset: 4, kind: JsonKind::Null };
    assert_eq!((value.offset, value.kind.clone()), (4, JsonKind::Null));
}

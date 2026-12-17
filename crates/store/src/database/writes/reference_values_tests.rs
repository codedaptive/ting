// codechi:test zit
//! `reference_values`: the reference's columns plus its member tail.

use persistence_kit::TypedValue;

use crate::database::test_store::reference;
use crate::database::writes::reference_values::reference_values;

#[test]
fn adds_the_member_tail_and_leaves_status_to_the_default() {
    let values = reference_values(&reference("a1", "store.get", "a.ts")).expect("values");
    assert_eq!(values["member_tail"], TypedValue::Text("get".into()));
    assert!(!values.contains_key("status"));
    assert!(!values.contains_key("id"));
}

// codechi:test zit
//! `node_values`: the node's columns plus its ASCII-lowered name.

use persistence_kit::TypedValue;

use crate::database::test_store::node;
use crate::database::writes::node_values::node_values;

#[test]
fn adds_the_name_with_ascii_letters_lowered_only() {
    let values = node_values(&node("x", "ÉcoleHTTP", "x.ts", 1)).expect("values");
    assert_eq!(values["name_lower"], TypedValue::Text("Écolehttp".into()));
    assert_eq!(values["name"], TypedValue::Text("ÉcoleHTTP".into()));
}

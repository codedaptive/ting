// codechi:test zut
use std::collections::HashSet;

use super::macro_method_id;
use ::kernel::ids::node_id;

#[test]
fn takes_the_node_id_then_the_column_then_a_count() {
    let mut taken = HashSet::new();
    let base = node_id("a.h", "method", "f", 3);
    assert_eq!(macro_method_id("a.h", "f", 3, 7, &mut taken), base);
    assert_eq!(macro_method_id("a.h", "f", 3, 7, &mut taken), format!("{base}:7"));
    assert_eq!(macro_method_id("a.h", "f", 3, 7, &mut taken), format!("{base}:7:1"));
    assert_eq!(macro_method_id("a.h", "f", 3, 7, &mut taken), format!("{base}:7:2"));
    assert_eq!(taken.len(), 4);
}

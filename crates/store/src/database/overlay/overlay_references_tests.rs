// codechi:test rit
use std::collections::HashMap;

use shared::UnresolvedReference;

use super::overlay_references::overlay_references;
use crate::database::test_store::reference;

fn numbered(name: &str, row_id: Option<i64>) -> UnresolvedReference {
    UnresolvedReference { row_id, ..reference("a", name, "a.ts") }
}

#[test]
fn overlay_references_renumbers_each_reference_to_its_overlay_row() {
    let input = [numbered("x", Some(10)), numbered("y", Some(11)), numbered("z", None), numbered("x", Some(10))];
    let locals = HashMap::from([(10, 1), (12, 2)]);
    let expected = [numbered("x", Some(1)), numbered("y", None), numbered("z", None), numbered("x", Some(1))];
    assert_eq!(overlay_references(&input, &locals), expected);
}

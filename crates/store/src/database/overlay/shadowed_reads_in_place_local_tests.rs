// codechi:test zit
//! Longer than its one-line code: the case table names a hit for each in-place pair and a miss for an overlay id and an
//! unknown id.

use std::collections::HashMap;

use super::shadowed_reads_fixture_tests::shadow;

#[test]
fn names_the_overlay_row_that_answers_as_a_base_row() {
    let shadow = shadow().with_in_place(HashMap::from([(4, 9), (5, 2)]));
    let cases = [(9, Some(4)), (2, Some(5)), (4, None), (7, None)];
    for (base_id, local) in cases {
        assert_eq!(shadow.in_place_local(base_id), local, "base id {base_id}");
    }
}

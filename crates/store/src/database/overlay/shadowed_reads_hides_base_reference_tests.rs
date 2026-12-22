// codechi:test zut
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::reference;

#[test]
fn hides_base_reference_passes_its_source_key_and_path() {
    let shadow = shadow();
    let mut pathless = reference("missing", "any", "gone.ts");
    pathless.file_path = None;
    for (row, expected) in [
        (reference("gone", "any", "visible.ts"), true),
        (reference("missing", "any", "gone.ts"), true),
        (pathless, false),
    ] {
        assert_eq!(shadow.hides_base_reference(&row), expected, "{} {:?}", row.from_node_id, row.file_path);
    }
}

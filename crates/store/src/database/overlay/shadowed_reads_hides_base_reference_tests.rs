// codechi:test zut
use super::shadowed_reads_fixture_tests::shadow;
use crate::database::test_store::reference;

#[test]
fn hides_base_reference_by_source_key_or_content_path() {
    let mut shadow = shadow();
    shadow.paths.insert("stat.ts".into());
    shadow.stat_paths.insert("stat.ts".into());
    let mut pathless = reference("missing", "any", "visible.ts");
    pathless.file_path = None;
    for (row, expected) in [
        (reference("gone", "any", "visible.ts"), true),
        (reference("x", "name", "x.ts"), true),
        (reference("missing", "any", "gone.ts"), true),
        (reference("missing", "any", "stat.ts"), false),
        (reference("missing", "any", "visible.ts"), false),
        (pathless, false),
    ] {
        assert_eq!(shadow.hides_base_reference(&row), expected, "{} {:?}", row.from_node_id, row.file_path);
    }
}

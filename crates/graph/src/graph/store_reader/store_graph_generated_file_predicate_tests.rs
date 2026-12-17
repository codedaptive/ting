// codechi:test rit
use ::shared::FileRecord;
use ::shared::Language;
use crate::graph::test_support::file;

use super::test_index::TestIndex;

#[test]
fn rit_a_flagged_path_or_a_generator_name_is_generated() {
    let flagged = FileRecord {
        generated: Some(true),
        ..file("src/payroll.go", Language::Go)
    };
    let files = [flagged, file("src/plain.go", Language::Go)];
    let index = TestIndex::new("graph-generated", &[], &[], &files);
    let paths = ["src/payroll.go".to_string(), "src/plain.go".to_string()];
    let is_generated = index.graph.generated_file_predicate(&paths);
    assert!(is_generated("src/payroll.go"));
    assert!(!is_generated("src/plain.go"));
    assert!(is_generated("api/rpc.pb.go"));
    // Outside `paths`, the name alone decides, flagged or not.
    assert!(!is_generated("src/unlisted.go"));
    drop(is_generated);
    assert!(index.graph.take_error().is_none());
}

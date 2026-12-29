// codechi:test zut
use std::path::Path;

use super::recorded_frameworks::recorded_frameworks;
use ::store::StoreError;

#[test]
fn zut_recorded_frameworks_answers_a_recorded_list_and_is_unreadable_without_one() {
    let root = Path::new("/project");
    let rows: [(Option<&str>, Option<&[&str]>); 5] = [
        (None, None),
        (Some(""), None),
        (Some("not json"), None),
        (Some("[]"), Some(&[])),
        (Some(r#"["react","vue"]"#), Some(&["react", "vue"])),
    ];
    for (recorded, expected) in rows {
        match (recorded_frameworks(recorded, root), expected) {
            (Ok(names), Some(expected)) => assert_eq!(names, expected, "{recorded:?}"),
            (Err(StoreError::Unreadable { path, reason }), None) => {
                assert_eq!((path.as_path(), reason.as_str()), (root, "sparse membership not read"), "{recorded:?}");
            }
            (answer, expected) => panic!("{recorded:?}: {answer:?}, expected {expected:?}"),
        }
    }
}

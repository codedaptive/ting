// codechi:test zit
use super::{python_annotation_evidence, PythonEvidence};

// Fork name-matcher.ts:27910-27924.
#[test]
fn zut_annotation_optional_union_and_quoted_type() {
    for annotation in ["Optional[C]", "C | None", "None | C", "\"C\""] {
        assert_eq!(python_annotation_evidence(annotation), Some(PythonEvidence::Type { name: "C".into(), class_level: false }), "{annotation}");
    }
}

#[test]
fn zut_annotation_runtime_and_unknown() {
    assert_eq!(python_annotation_evidence("list"), Some(PythonEvidence::Runtime));
    assert_eq!(python_annotation_evidence("List[C]"), Some(PythonEvidence::Runtime));
    assert_eq!(python_annotation_evidence("Box[C]"), None);
    assert_eq!(python_annotation_evidence("Any"), None);
}

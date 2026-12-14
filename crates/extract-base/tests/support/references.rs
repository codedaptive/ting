use crate::test_tables::TestTables;
use ::kernel::buffers::RefRow;
use ::kernel::buffers::FUNCTION_REF_CODE;
use ::kernel::buffers::NONE;
use ::kernel::buffers::REF_FLAG_FILE_PATH;
use ::shared_model::EdgeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;
use extract_base::KernelError;
use extract_base::decode::decode_tables;

use shared_model::Language;

fn decode_one(mut t: TestTables, row: RefRow, flags: u8) -> Result<UnresolvedReference, KernelError> {
    t.tables.push_ref_flagged(&row, flags);
    let file = t.plain_node(0, "a.rb", "file:a.rb");
    let item = t.plain_node(7, "f", "class:1");
    t.tables.push_node(&file);
    t.tables.push_node(&item);
    Ok(decode_tables(&t.finish(), "lib/a.rb", Language::Ruby)?
        .unresolved_references
        .remove(0))
}

#[test]
fn reference_flags_kinds_and_candidates_follow_the_wire_layout() {
    let mut t = TestTables::default();
    let row = t.plain_ref(1, 1, "helper");
    let r = decode_one(t, row, 0).unwrap();
    assert_eq!(r.from_node_id, "class:1");
    assert_eq!(r.reference_name, "helper");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!((r.line, r.column), (3, 4));
    assert_eq!((r.file_path, r.language, r.candidates, r.row_id), (None, None, None, None));

    let mut t = TestTables::default();
    let row = t.plain_ref(1, 5, "Comparable");
    let r = decode_one(t, row, REF_FLAG_FILE_PATH).unwrap();
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Implements));
    assert_eq!(r.file_path.as_deref(), Some("lib/a.rb"));
    assert_eq!(r.language, None);

    let mut t = TestTables::default();
    let row = t.plain_ref(0, FUNCTION_REF_CODE, "onClick");
    assert_eq!(decode_one(t, row, 0).unwrap().reference_kind, ReferenceKind::FunctionRef);

    let mut t = TestTables::default();
    let mut row = t.plain_ref(NONE, 2, "os");
    row.from_id_str = t.arena.put("import:77");
    row.candidates = t.arena.put("os\0os.path");
    let r = decode_one(t, row, 0).unwrap();
    assert_eq!(r.from_node_id, "import:77");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Imports));
    assert_eq!(r.candidates, Some(vec!["os".to_string(), "os.path".to_string()]));
}

#[test]
fn invalid_reference_kinds_and_missing_names_fail_decoding() {
    let mut t = TestTables::default();
    let row = t.plain_ref(0, 13, "x");
    assert!(matches!(decode_one(t, row, 0), Err(KernelError::Decode(_))));

    let mut t = TestTables::default();
    let mut row = t.plain_ref(0, 1, "x");
    row.reference_name = ::kernel::buffers::NONE_STR;
    assert!(matches!(decode_one(t, row, 0), Err(KernelError::Decode(_))));
}

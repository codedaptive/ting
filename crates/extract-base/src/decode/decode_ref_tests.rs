// codechi:test rit
use super::decode_ref::decode_ref;
use super::test_tables::TestTables;
use ::kernel::buffers::RefRow;
use ::kernel::buffers::FUNCTION_REF_CODE;
use ::kernel::buffers::NONE;
use ::kernel::buffers::REF_FLAG_FILE_PATH;
use ::kernel::buffers::REF_ROW_SIZE;
use crate::KernelError;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;

fn ids() -> Vec<String> {
    vec!["file:a.rb".to_string(), "class:1".to_string()]
}

fn decode_one(mut t: TestTables, row: RefRow, flags: u8) -> Result<UnresolvedReference, KernelError> {
    t.tables.push_ref_flagged(&row, flags);
    let out = t.finish();
    decode_ref(&out.refs[..REF_ROW_SIZE], &out.arena, &ids(), "lib/a.rb")
}

#[test]
fn an_ordinary_ref_has_no_file_path_language_candidates_or_row_id() {
    let mut t = TestTables::default();
    let row = t.plain_ref(1, 1, "helper");
    let r = decode_one(t, row, 0).unwrap();
    assert_eq!(r.from_node_id, "class:1");
    assert_eq!(r.reference_name, "helper");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!((r.line, r.column), (3, 4));
    assert_eq!((r.file_path, r.language, r.candidates, r.row_id), (None, None, None, None));
}

#[test]
fn the_file_path_flag_attaches_the_decoded_files_path() {
    let mut t = TestTables::default();
    let row = t.plain_ref(1, 5, "Comparable");
    let r = decode_one(t, row, REF_FLAG_FILE_PATH).unwrap();
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Implements));
    assert_eq!(r.file_path.as_deref(), Some("lib/a.rb"));
    assert_eq!(r.language, None);
}

#[test]
fn the_function_ref_code_is_function_ref() {
    let mut t = TestTables::default();
    let row = t.plain_ref(0, FUNCTION_REF_CODE, "onClick");
    assert_eq!(decode_one(t, row, 0).unwrap().reference_kind, ReferenceKind::FunctionRef);
}

#[test]
fn candidates_and_the_from_id_string_decode() {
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
fn a_kind_that_is_neither_an_edge_kind_nor_function_ref_is_a_decode_error() {
    let mut t = TestTables::default();
    let row = t.plain_ref(0, 13, "x");
    assert!(matches!(decode_one(t, row, 0), Err(KernelError::Decode(_))));
}

#[test]
fn a_missing_reference_name_is_a_decode_error() {
    let mut t = TestTables::default();
    let mut row = t.plain_ref(0, 1, "x");
    row.reference_name = ::kernel::buffers::NONE_STR;
    assert!(matches!(decode_one(t, row, 0), Err(KernelError::Decode(_))));
}

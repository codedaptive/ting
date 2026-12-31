// codechi:test zit
use super::endpoint_id::endpoint_id;
use super::test_tables::str_ref;
use ::kernel::buffers::NONE;
use crate::KernelError;

fn ids() -> Vec<String> {
    vec!["file:a.ts".to_string(), "function:1234".to_string()]
}

#[test]
fn a_row_index_takes_that_node_rows_id() {
    assert_eq!(endpoint_id(1, b"", &str_ref(NONE, 0), 0, &ids()), Ok("function:1234".to_string()));
}

#[test]
fn no_row_index_takes_the_id_string() {
    assert_eq!(endpoint_id(NONE, b"class:ff", &str_ref(0, 8), 0, &ids()), Ok("class:ff".to_string()));
}

#[test]
fn no_row_index_and_no_id_string_is_a_decode_error() {
    assert!(matches!(endpoint_id(NONE, b"", &str_ref(NONE, 0), 0, &ids()), Err(KernelError::Decode(_))));
}

#[test]
fn a_row_index_past_the_node_table_is_a_decode_error() {
    assert!(matches!(endpoint_id(2, b"", &str_ref(NONE, 0), 0, &ids()), Err(KernelError::Decode(_))));
}

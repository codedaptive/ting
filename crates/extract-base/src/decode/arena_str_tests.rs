// codechi:test zit
use super::arena_str::arena_str;
use super::test_tables::str_ref;
use ::kernel::buffers::NONE;
use crate::KernelError;

#[test]
fn absent_offset_is_none() {
    assert_eq!(arena_str(b"abc", &str_ref(NONE, 0), 0), Ok(None));
}

#[test]
fn present_offset_reads_the_arena_slice() {
    assert_eq!(arena_str(b"hello world", &str_ref(6, 5), 0), Ok(Some("world".to_string())));
}

#[test]
fn empty_present_string_is_some_empty() {
    assert_eq!(arena_str(b"abc", &str_ref(1, 0), 0), Ok(Some(String::new())));
}

#[test]
fn reads_at_the_given_row_offset() {
    let mut row = vec![0u8; 4];
    row.extend(str_ref(0, 3));
    assert_eq!(arena_str(b"abc", &row, 4), Ok(Some("abc".to_string())));
}

#[test]
fn slice_past_the_arena_is_a_decode_error() {
    assert!(matches!(arena_str(b"abc", &str_ref(2, 5), 0), Err(KernelError::Decode(_))));
}

#[test]
fn invalid_utf8_decodes_lossily_as_node_buffers_do() {
    assert_eq!(arena_str(&[b'a', 0xff, b'b'], &str_ref(0, 3), 0), Ok(Some("a\u{fffd}b".to_string())));
}

// codechi:test zit
use super::arena_list::arena_list;
use super::test_tables::str_ref;
use ::kernel::buffers::NONE;

#[test]
fn absent_list_is_none() {
    assert_eq!(arena_list(b"a\0b", &str_ref(NONE, 0), 0), Ok(None));
}

#[test]
fn nul_joined_list_splits_into_items() {
    let list = arena_list(b"@Get\0@Auth\0x", &str_ref(0, 10), 0).unwrap();
    assert_eq!(list, Some(vec!["@Get".to_string(), "@Auth".to_string()]));
}

#[test]
fn present_empty_string_is_one_empty_item_as_split_gives() {
    assert_eq!(arena_list(b"abc", &str_ref(0, 0), 0), Ok(Some(vec![String::new()])));
}

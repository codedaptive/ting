// codechi:test zut
//! `cpp_parent_scope`: the text before the last `::`.

use super::cpp_parent_scope::cpp_parent_scope;

#[test]
fn zut_parent_of_nested_and_top_level_names() {
    assert_eq!(cpp_parent_scope("leveldb::MemTable::Table"), "leveldb::MemTable");
    assert_eq!(cpp_parent_scope("ns::T"), "ns");
    assert_eq!(cpp_parent_scope("T"), "");
    assert_eq!(cpp_parent_scope(""), "");
}

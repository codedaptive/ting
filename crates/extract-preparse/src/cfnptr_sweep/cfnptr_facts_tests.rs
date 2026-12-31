// codechi:test zut
use super::CfnptrFacts;

#[test]
fn default_is_a_file_with_no_facts() {
    let facts = CfnptrFacts::default();
    assert!(facts.fn_ptr_typedefs.is_empty() && facts.structs.is_empty() && facts.includes.is_empty());
    assert!(!facts.inline_ptr);
}

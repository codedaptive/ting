// codechi:test zut
use super::is_binding_name::is_binding_name;

#[test]
fn lower_case_words_bind_and_keywords_and_types_do_not() {
    for id in ["x", "_tail", "opts2"] {
        assert!(is_binding_name(id), "{id}");
    }
    for id in ["Some", "MAX", "ref", "mut", "_", "self", "", "a-b"] {
        assert!(!is_binding_name(id), "{id}");
    }
}

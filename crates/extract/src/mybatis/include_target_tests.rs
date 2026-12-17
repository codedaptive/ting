// codechi:test zut
use super::include_target;

#[test]
fn a_dotted_refid_names_another_mappers_fragment() {
    assert_eq!(include_target("com.example.M", "com.example.M.base"), "com.example.M::base");
    assert_eq!(include_target("", "Other.frag"), "Other::frag");
}

#[test]
fn a_bare_refid_takes_the_namespace_when_there_is_one() {
    assert_eq!(include_target("com.example.M", "base"), "com.example.M::base");
    assert_eq!(include_target("", "frag"), "frag");
}

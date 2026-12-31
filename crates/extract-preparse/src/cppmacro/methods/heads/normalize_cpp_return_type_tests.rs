// codechi:test zut
use super::normalize_cpp_return_type;

fn norm(s: &str) -> Option<String> {
    let units: Vec<u16> = s.encode_utf16().collect();
    normalize_cpp_return_type(&units)
}

#[test]
fn unwraps_and_strips_to_the_class_name() {
    assert_eq!(norm("const Descriptor*"), Some("Descriptor".into()));
    assert_eq!(norm("std::unique_ptr<Widget>"), Some("Widget".into()));
    assert_eq!(norm("std :: shared_ptr < const ns::Node >&"), Some("Node".into()));
    assert_eq!(norm("absl::string_view"), Some("string_view".into()));
    assert_eq!(norm("typename Map<K, V>::iterator"), Some("iterator".into()));
    assert_eq!(norm("struct Foo &&"), Some("Foo".into()));
}

#[test]
fn is_none_for_built_ins_and_what_is_no_identifier() {
    for raw in ["int", "  ", "const char*", "unsigned long", "std::size_t", "void", "", "a-b", "::"] {
        assert_eq!(norm(raw), None, "{raw:?}");
    }
}

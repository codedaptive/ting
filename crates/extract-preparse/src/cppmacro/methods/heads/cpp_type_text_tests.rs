// codechi:test zut
use super::cpp_type_text;

fn type_text(s: &str) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    String::from_utf16_lossy(&cpp_type_text(&units))
}

#[test]
fn strips_headers_attributes_specifiers_and_macros_in_front() {
    assert_eq!(type_text(" inline const Descriptor* "), "const Descriptor*");
    assert_eq!(type_text("template <> inline bool"), "bool");
    assert_eq!(type_text("template <typename T, int K> static constexpr T"), "T");
    assert_eq!(type_text("[[nodiscard]] inline PROTOBUF_NOINLINE int"), "int");
    assert_eq!(type_text("ABSL_ATTR(x, y) static Foo"), "Foo");
}

#[test]
fn keeps_what_is_no_prefix() {
    assert_eq!(type_text("inlined_vector"), "inlined_vector");
    assert_eq!(type_text("FOO_BAR"), "FOO_BAR");
    assert_eq!(type_text("Foo_Bar x"), "Foo_Bar x");
    assert_eq!(type_text("template <class T"), "");
}

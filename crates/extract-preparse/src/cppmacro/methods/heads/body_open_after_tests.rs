// codechi:test zut
use super::body_open_after;

#[test]
fn steps_over_qualifiers_to_the_body() {
    assert_eq!(body_open_after(b" const {", 0), Some(7));
    assert_eq!(body_open_after(b" const noexcept(true) override {", 0), Some(31));
    assert_eq!(body_open_after(b" && [[nodiscard]] ABSL_ATTR(x) {", 0), Some(31));
    assert_eq!(body_open_after(b" const -> std::map<int, int> {", 0), Some(29));
    assert_eq!(body_open_after(b" throw() {", 0), Some(9));
}

#[test]
fn is_none_for_a_declaration_default_or_initializer_list() {
    for text in [&b" const;"[..], b" = default;", b" : x_(0) {", b" -> int;", b" Foo {", b" const", b" [[x"] {
        assert_eq!(body_open_after(text, 0), None, "{:?}", String::from_utf8_lossy(text));
    }
}

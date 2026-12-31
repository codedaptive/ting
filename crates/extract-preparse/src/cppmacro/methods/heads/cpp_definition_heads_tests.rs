// codechi:test zut
use super::cpp_definition_heads;

/// Each head as `receiver|name|return text|head`.
fn heads(text: &str) -> Vec<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    cpp_definition_heads(&units)
        .into_iter()
        .map(|h| format!("{}|{}|{}|{}", h.receiver, h.name, String::from_utf16_lossy(&h.return_text), h.head))
        .collect()
}

#[test]
fn reads_each_top_level_definition() {
    let text = "  inline absl::string_view Descriptor::name() const { return all_names_.name(); } \
                inline absl::string_view Descriptor::full_name() const {\n    return x;\n  }";
    assert_eq!(
        heads(text),
        vec![
            "Descriptor|name|inline absl::string_view|inline absl::string_view Descriptor::name() const",
            "Descriptor|full_name|inline absl::string_view|inline absl::string_view Descriptor::full_name() const",
        ]
    );
}

#[test]
fn drops_template_arguments_and_keeps_operators() {
    assert_eq!(
        heads(" template <> inline bool Wire::Read<int, 1>(int* value) { return true; }"),
        vec!["Wire|Read|template <> inline bool|template <> inline bool Wire::Read<int, 1>(int* value)"]
    );
    assert_eq!(heads("bool Box<T>::operator==(const Box& o) const { return 1; }")[0], "Box|operator==|bool|bool Box<T>::operator==(const Box& o) const");
}

#[test]
fn skips_declarations_calls_and_scopes() {
    assert!(heads(" int C::Size() const;").is_empty());
    assert!(heads(" Widget::Log(x);").is_empty());
    assert!(heads(" inline void name_fn() {}").is_empty());
    // A class body is stepped over: the definition after it starts a new segment.
    assert_eq!(
        heads("struct S { void f() {} }; int S::g() { return 0; }"),
        vec!["S|g|int|int S::g()"]
    );
}

#[test]
fn a_constructor_is_read_and_an_unbalanced_body_ends_the_reading() {
    assert_eq!(heads(" inline C::C() {}"), vec!["C|C|inline|inline C::C()"]);
    // The head is taken before its body is closed, as in the fork; nothing after it is read.
    assert_eq!(heads(" void C::f() { if (x) { void C::g() {}"), vec!["C|f|void|void C::f()"]);
}

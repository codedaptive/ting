// codechi:test zut
use super::blank_cpp_leading_attribute_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_leading_attribute_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank_word(src: &str, word: &str) -> String {
    src.replacen(word, &" ".repeat(word.len()), 1)
}

#[test]
fn blanks_macros_that_open_a_declaration() {
    let name = "  PROTOBUF_FUTURE_ADD_EARLY_NODISCARD absl::string_view name() const { return name_; }";
    assert_eq!(run(name), blank_word(name, "PROTOBUF_FUTURE_ADD_EARLY_NODISCARD"));
    let clear = "ABSL_ATTRIBUTE_REINITIALIZES void Clear();";
    assert_eq!(run(clear), blank_word(clear, "ABSL_ATTRIBUTE_REINITIALIZES"));
    let attr = "[[nodiscard]] PROTOBUF_NDEBUG_INLINE Ptr<T> Make(int n);";
    assert_eq!(run(attr), blank_word(attr, "PROTOBUF_NDEBUG_INLINE"));
    let ctor = "PROTOBUF_NDEBUG_INLINE Any::Impl_::Impl_(int x)";
    assert_eq!(run(ctor), blank_word(ctor, "PROTOBUF_NDEBUG_INLINE"));
    let stacked = "GTEST_API_ FOO_X std::string JoinAsTuple(const Strings& fields);";
    assert_eq!(run(stacked), blank_word(&blank_word(stacked, "GTEST_API_"), "FOO_X"));
}

#[test]
fn leaves_a_type_followed_by_its_name() {
    for src in ["DWORD_PTR value = 0;", "HANDLE_T Open(int x);", "SIZE_T const n = 1;", "  x = FOO_BAR + 1;"] {
        assert_eq!(run(src), src);
    }
}

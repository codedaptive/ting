// codechi:test zut
use super::blank_cpp_trailing_attribute_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_trailing_attribute_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank_word(src: &str, word: &str) -> String {
    src.replacen(word, &" ".repeat(word.len()), 1)
}

#[test]
fn blanks_attributes_after_a_parameter_list() {
    let bound = "const Set& unknown_fields() const\n      ABSL_ATTRIBUTE_LIFETIME_BOUND {";
    assert_eq!(run(bound), blank_word(bound, "ABSL_ATTRIBUTE_LIFETIME_BOUND"));
    let dtor = "  ~Any() PROTOBUF_FINAL;";
    assert_eq!(run(dtor), blank_word(dtor, "PROTOBUF_FINAL"));
    let lock = "void Wait() LOCKS_EXCLUDED(mu_) EXTRA_X {";
    assert_eq!(run(lock), blank_word(&blank_word(lock, "LOCKS_EXCLUDED(mu_)"), "EXTRA_X"));
    let op = "bool operator==(const A& o) const NOEXCEPT_X override;";
    assert_eq!(run(op), blank_word(op, "NOEXCEPT_X"));
}

#[test]
fn leaves_keywords_casts_macro_calls_and_blank_lines() {
    for src in [
        "if (x) FOO_BAR;",
        "y = (int) MAX_VALUE;",
        "FMT_PRAGMA(x)\nTEST(a, b) {",
        "void f()\n\nMACRO_X {",
        "#if !defined(X)\nTEST_X {",
        "void f() FOO_BAR + 1;",
    ] {
        assert_eq!(run(src), src);
    }
}

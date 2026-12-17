// codechi:test zut
use super::blank_cpp_export_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_export_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank_word(src: &str, word: &str) -> String {
    src.replace(word, &" ".repeat(word.len()))
}

#[test]
fn blanks_the_macros_of_a_class_head() {
    let src = "class MYLIB_API Meter : public Forward {";
    assert_eq!(run(src), blank_word(src, "MYLIB_API"));
    let pb = "class PROTOBUF_EXPORT  PROTOBUF_FUTURE_ADD_EARLY_WARN_UNUSED Any final : public Message";
    assert_eq!(run(pb), blank_word(&blank_word(pb, "PROTOBUF_EXPORT"), "PROTOBUF_FUTURE_ADD_EARLY_WARN_UNUSED"));
    let align = "struct ALIGN_AS(64U) HandleImpl : public ClockHandle {";
    assert_eq!(run(align), blank_word(align, "ALIGN_AS(64U)"));
    let spec = "class PROTOBUF_DECLSPEC_EMPTY_BASES Proxy<T, U> {";
    assert_eq!(run(spec), blank_word(spec, "PROTOBUF_DECLSPEC_EMPTY_BASES"));
    // The last name before the guard is the class, even in capitals.
    let caps = "class EXPORT FOO {";
    assert_eq!(run(caps), blank_word(caps, "EXPORT"));
}

#[test]
fn leaves_variables_and_comment_separated_heads() {
    for src in ["struct FOO var;", "class FOO obj = make();", "class FOO final {", "class /* x */ FOO_API Name {"] {
        assert_eq!(run(src), src);
    }
}

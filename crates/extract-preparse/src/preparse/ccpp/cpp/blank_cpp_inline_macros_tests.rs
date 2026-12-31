// codechi:test zut
use super::blank_cpp_inline_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_inline_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

#[test]
fn blanks_listed_macros_in_specifier_position() {
    let src = "FORCEINLINE FString GetName() const;\n_FORCE_INLINE_ void f();\nchar_t* PUGIXML_FUNCTION as_wide(x);";
    let want = src.replace("FORCEINLINE", "           ").replace("_FORCE_INLINE_", &" ".repeat(14)).replace("PUGIXML_FUNCTION", &" ".repeat(16));
    assert_eq!(run(src), want);
}

#[test]
fn leaves_values_and_longer_words() {
    for src in ["x = FORCEINLINE ? a : b;", "FORCEINLINE_SOMETHINGELSE int f();", "HRESULT DoIt();", "FORCEINLINE\n(x)"] {
        assert_eq!(run(src), src);
    }
}

// codechi:test zut
use super::blank_cpp_declarator_attribute_macros;

fn run(s: &str) -> String {
    String::from_utf16_lossy(&blank_cpp_declarator_attribute_macros(&s.encode_utf16().collect::<Vec<u16>>()))
}

fn blank_word(src: &str, word: &str) -> String {
    src.replace(word, &" ".repeat(word.len()))
}

#[test]
fn blanks_annotations_after_declared_names() {
    let field = "  port::CondVar cv GUARDED_BY(mu);";
    assert_eq!(run(field), blank_word(field, "GUARDED_BY(mu)"));
    let param = "void f(const absl::Cord* cord ABSL_ATTRIBUTE_LIFETIME_BOUND);";
    assert_eq!(run(param), blank_word(param, "ABSL_ATTRIBUTE_LIFETIME_BOUND"));
    let array = "const int offsets[] ABSL_SECTION(cold) = {";
    assert_eq!(run(array), blank_word(array, "ABSL_SECTION(cold)"));
    let count = "  int count_ GUARDED_BY(mu_);";
    assert_eq!(run(count), blank_word(count, "GUARDED_BY(mu_)"));
}

#[test]
fn leaves_capital_variables_typedefs_and_expressions() {
    for src in ["Foo DEFAULT_OPTIONS;", "const Foo kMAX_SIZE;", "typedef Foo BAR_T;", "return x FOO_X;", "f(a, b FOO_X)", "int x = a == B_C;", "x /*c*/ FOO_X;"] {
        assert_eq!(run(src), src);
    }
}

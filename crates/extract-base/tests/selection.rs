use extract_base::preprocess::pre_parse;
use ::shared_model::Language;
use std::borrow::Cow;

#[test]
fn kotlin_pre_parse_rewrites_ranges_and_borrows_unchanged_source() {
    let source = "(0..<10).map { it }";
    assert_eq!(pre_parse("BindingTest.kt", source, Language::Kotlin), "(0.. 10).map { it }");
    let unchanged = "fun main() {}";
    assert!(matches!(pre_parse("Main.kt", unchanged, Language::Kotlin), Cow::Borrowed(s) if s == unchanged));
}

#[test]
fn csharp_blanks_its_conditional_directives() {
    let src = "class A {\n#if X\n  void F() {}\n#endif\n}\n";
    assert_eq!(pre_parse("A.cs", src, Language::Csharp), "class A {\n     \n  void F() {}\n      \n}\n");
}

#[test]
fn a_language_without_a_hook_reads_its_source_as_written() {
    let src = "#if X\nfoo\n#endif\n";
    for language in [Language::Java, Language::Python, Language::Go] {
        assert_eq!(pre_parse("a.x", src, language), src);
    }
}

#[test]
fn c_and_cpp_choose_distinct_passes_and_use_the_cpp_extension() {
    let src = "auto x = 1;";
    assert_eq!(pre_parse("x.c", src, Language::C), "     x = 1;");
    assert!(matches!(pre_parse("x.cpp", src, Language::Cpp), Cow::Borrowed(_)));
    let call = "void f() { k<<<1, 2>>>(x); }";
    assert!(!pre_parse("x.cu", call, Language::Cpp).contains("<<<"));
}

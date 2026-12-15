use extract_base::preprocess::{c, cpp, csharp};
use std::borrow::Cow;

#[test]
fn leading_attributes_require_three_letters_and_a_definition() {
    let text = "API int foo(void) {\nAB int bar(void) {\nAPI call();";
    assert_eq!(c(text), text.replacen("API", "   ", 1));
}

#[test]
fn only_strong_cuda_markers_enable_the_pass() {
    for marker in ["__global__", "__device__", "__constant__", "cudaStream_t"] {
        let text = format!("{marker} int x;\nvoid f() {{ k<<<1, 2>>>(x); }}");
        assert!(!cpp(&text, "kernel.h").contains("<<<"));
    }
    let launch = "dim3 grid; f<<<a,b>>>();";
    assert_eq!(cpp(launch, "kernel.h"), launch);
    assert!(matches!(cpp("", ""), Cow::Borrowed("")));
}

#[test]
fn directives_restore_continuations_and_leave_code_blanked() {
    let directive = " #define A \\\r\nFOO_API int f();\r\n";
    let text = format!("{directive}FOO_API int g();");
    assert_eq!(cpp(&text, "x.h"), format!("{directive}        int g();"));
}

#[test]
fn class_heads_are_masked_but_api_prefixes_are_textual() {
    let decl = "class API_MACRO Name {";
    assert_eq!(cpp(decl, "x.cpp"), decl.replace("API_MACRO", "         "));
    for text in [
        "/* class API_MACRO Name { */\r\n",
        "const char *s = \"class API_MACRO Name {\";",
        "/* unfinished\nclass API_MACRO Name {",
        "// café\r\nconst char *s = \"😀\";",
    ] {
        assert_eq!(cpp(text, "x.cpp"), text);
    }
    // The separate visibility-prefix pass runs on the source text, including comments and strings.
    for text in ["/* FOO_API void g(); */\r\n", "const char *s = \"FOO_API void f();\";"] {
        assert_eq!(cpp(text, "x.cpp"), text.replace("FOO_API", "       "));
    }
}

#[test]
fn conditional_lines_keep_both_branches_and_utf16_columns() {
    let source = "#if 😀\r\nA\n#elif B\nB\n#else\nC\n#endif\n";
    assert_eq!(csharp(source), "       \nA\n       \nB\n     \nC\n      \n");
    let plain = "#region X\n#pragma once\n#nullable enable\n";
    assert!(matches!(csharp(plain), Cow::Borrowed(s) if s == plain));
}

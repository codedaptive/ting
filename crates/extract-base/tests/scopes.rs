//! The fork's `scanCppBraceScopes` cases (`__tests__/cpp-brace-scopes.test.ts`).

use extract_base::cppmacro::scan_cpp_brace_scopes;

fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// JavaScript's `indexOf`, in UTF-16 units.
fn at(source: &str, needle: &str) -> usize {
    source
        .find(needle)
        .map(|b| source[..b].encode_utf16().count())
        .unwrap_or(usize::MAX)
}

#[test]
fn matches_braces_past_comments_literals_and_preprocessor_lines() {
    let source = [
        "namespace a {",
        "// } a comment",
        "/* { */ const char* s = \"}{\";",
        "char c = '}'; int n = 1'000'000;",
        "auto r = R\"x(})x\";",
        "#define OPEN {",
        "struct S { int x; };",
        "}",
        "",
    ]
    .join("\n");
    let scopes = scan_cpp_brace_scopes(&units(&source)).unwrap();
    assert_eq!(scopes.close_of(at(&source, "{")), source.rfind('}'));
    let strukt = at(&source, "S {") + 2;
    let close = scopes.close_of(strukt).unwrap();
    assert_eq!(&source[strukt..=close], "{ int x; }");
    assert_eq!(scopes.namespaces_at(strukt), vec!["a"]);
}

#[test]
fn reads_each_if_branch_from_the_braces_open_at_the_if() {
    let source = [
        "namespace a {",
        "#if defined(X)",
        "struct S : Base {",
        "#else",
        "struct S {",
        "#endif",
        "  int x;",
        "};",
        "struct T {};",
        "}",
        "",
    ]
    .join("\n");
    let scopes = scan_cpp_brace_scopes(&units(&source)).unwrap();
    assert_eq!(scopes.close_of(at(&source, "Base {") + 5), Some(at(&source, "};")));
    assert_eq!(scopes.namespaces_at(at(&source, "struct T")), vec!["a"]);
}

#[test]
fn names_namespaces_as_written_and_skips_what_declares_none() {
    let source = [
        "namespace a::b {",
        "namespace [[deprecated]] c {",
        "inline namespace v1 {",
        "namespace {",
        "using namespace std;",
        "namespace fs = std::filesystem;",
        "int here;",
        "}",
        "}",
        "}",
        "}",
        "namespace std _GLIBCXX_VISIBILITY(default) {",
        "int there;",
        "}",
        "",
    ]
    .join("\n");
    let scopes = scan_cpp_brace_scopes(&units(&source)).unwrap();
    assert_eq!(scopes.namespaces_at(at(&source, "int here")), vec!["a::b", "c", "v1"]);
    assert_eq!(scopes.namespaces_at(at(&source, "int there")), vec!["std"]);
    assert!(scopes.at_namespace_scope(at(&source, "int here")));
}

#[test]
fn gives_up_on_braces_that_do_not_balance() {
    assert!(scan_cpp_brace_scopes(&units("namespace a {\nint x;\n")).is_none());
    assert!(scan_cpp_brace_scopes(&units("int x;\n}\n")).is_none());
}

#[test]
fn places_offsets_in_utf16_columns_as_the_parser_does() {
    let source = "namespace n {\n/* é😀 */ class C { int x; };\n}\n";
    let scopes = scan_cpp_brace_scopes(&units(source)).unwrap();
    let close = scopes.close_of(at(source, "{ int")).unwrap();
    assert_eq!(scopes.position_of(close + 1), (2, 28));
}

#[test]
fn namespace_scope_ends_inside_a_class_function_or_linkage_block() {
    let source = "namespace n {\nclass C { int x; };\nint f() { return 0; }\nextern \"C\" { int g; }\nint y;\n}\n";
    let scopes = scan_cpp_brace_scopes(&units(source)).unwrap();
    assert!(!scopes.at_namespace_scope(at(source, "int x")));
    assert!(!scopes.at_namespace_scope(at(source, "return")));
    assert!(!scopes.at_namespace_scope(at(source, "int g")));
    assert!(scopes.at_namespace_scope(at(source, "int y")));
    assert!(scopes.at_namespace_scope(0));
}

#[test]
fn a_byte_order_mark_leaves_line_one_a_directive() {
    let source = "\u{feff}#define OPEN {\nint x;\n";
    assert!(scan_cpp_brace_scopes(&units(source)).is_some());
}

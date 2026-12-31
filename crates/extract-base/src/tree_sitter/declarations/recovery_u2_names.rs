// codechi:test zit
//! Recovery U2, names: the pinned `extractNameRaw` declarator unwrapping (C and C++ pointer, reference and nested
//! function declarators), Lua dotted and method names, and Dart method signatures, asserted through the entry point
//! with each language's own grammar. The empty-hook fallthrough is a guard on covered behaviour.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use crate::tree_sitter::LanguageHooks;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

// Expected: the pinned walker unwraps pointer_declarator (`declarator` field) down to function_declarator, then reads
// its inner identifier, so every return shape is named `get`.
#[test]
fn recovery_u2_c_declarator_unwraps_pointer_returns_to_the_function_name() {
    let mut native = Native::new("c", Language::C);
    native.functions = &["function_definition"];
    native.name = "declarator";
    for source in [
        "int get(void) { return 0; }",
        "int *get(void) { return 0; }",
        "int **get(void) { return 0; }",
    ] {
        let result = extract_checked("src/test.c", source, &native);
        assert_eq!(kinds_named(&result, "get"), [NodeKind::Function], "{source}");
    }
}

// Expected: reference_declarator has no `declarator` field, so the pinned walker takes namedChild(0) and unwraps it
// the same way. Both `&` and `&&` returns are named `get`.
#[test]
fn recovery_u2_cpp_reference_returns_are_named_by_their_function_not_the_ampersand() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.functions = &["function_definition"];
    native.name = "declarator";
    for source in [
        "int &get() { static int v = 0; return v; }",
        "int &&get() { static int v = 0; return v; }",
    ] {
        let result = extract_checked("src/test.cpp", source, &native);
        assert_eq!(kinds_named(&result, "get"), [NodeKind::Function], "{source}");
    }
}

// Expected: a Lua `function t.f()` or `function t:m()` name node is a dot or method index expression, and the
// pinned walker names it by its trailing field or method.
#[test]
fn recovery_u2_lua_dotted_and_method_names_are_their_trailing_field() {
    let mut native = Native::new("lua", Language::Lua);
    native.functions = &["function_declaration"];
    for (source, name) in [
        ("function t.f() return 1 end", "f"),
        ("function t:m() return 1 end", "m"),
    ] {
        let result = extract_checked("src/test.lua", source, &native);
        assert_eq!(kinds_named(&result, name), [NodeKind::Function], "{source}");
    }
}

// Expected: a Dart method_signature has no `name` field; the pinned walker reads the identifier inside its inner
// function_signature.
#[test]
fn recovery_u2_dart_method_signature_is_named_by_its_inner_signature_identifier() {
    let mut native = Native::new("dart", Language::Dart);
    native.classes = &["class_definition"];
    native.methods = &["method_signature"];
    let result = extract_checked("src/test.dart", "class A { void run() {} }", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Method]);
}

struct EmptyHookName;
impl LanguageHooks for EmptyHookName {
    fn resolve_name(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some(String::new())
    }
}

// Guard, covered: the pinned `if (hookName)` treats an empty hook result as absent, so the configured field wins.
#[test]
fn recovery_u2_an_empty_hook_name_falls_through_to_the_configured_field() {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.hooks = Box::new(EmptyHookName);
    let result = extract_checked("src/test.rs", "fn plain() {}", &native);
    assert_eq!(kinds_named(&result, "plain"), [NodeKind::Function]);
}

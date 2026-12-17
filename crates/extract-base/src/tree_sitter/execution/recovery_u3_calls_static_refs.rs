// codechi:test rit
//! Test-only static-member reference controls (recovery U3): a capitalized receiver of a member value read is a
//! `references` edge at the receiver's position. Pins are f2b04c92 src/extraction/tree-sitter.ts: extractStaticMemberRef
//! (6746-6835), pushStaticMemberRef (6837-6845), MEMBER_ACCESS_TYPES and STATIC_MEMBER_LANGS (369-398), the Rust
//! non-member parents (404-407) and the body caller (visitFunctionBody 7597). A call's callee is skipped: the call
//! extractor already links it.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{c_family, edges_in, kotlin, located_in, swift};
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

fn references_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<(&'a str, u32, u32)> {
    located_in(result, owner, EdgeKind::References)
}

fn names_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    edges_in(result, owner, EdgeKind::References)
}

fn csharp_native() -> Native {
    Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["invocation_expression"],
        ..Native::bound("csharp", Language::Csharp)
    }
}

fn java_native() -> Native {
    Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["method_invocation"],
        ..Native::bound("java", Language::Java)
    }
}

// Pinned (extractStaticMemberRef 6812-6833 and pushStaticMemberRef 6837-6845): `Color.Red` in a C# body references
// `Color` at the receiver's own position; the lowercase `obj.Size` references nothing.
#[test]
fn recovery_u3_csharp_member_value_read_references_the_capitalized_receiver_at_its_position() {
    let result = extract_checked(
        "src/C.cs",
        "class C { void F() { var c = Color.Red; var d = obj.Size; } }",
        &csharp_native(),
    );
    assert_eq!(references_in(&result, "F"), [("Color", 1, 29)]);
}

// Pinned (extractStaticMemberRef 6803-6813, the skip for a call's callee): `Color.Make()` links the method by its
// call and references no type. Guard: no reference is emitted today either.
#[test]
fn guard_recovery_u3_csharp_static_call_is_linked_by_its_call_not_a_reference() {
    let result = extract_checked("src/C.cs", "class C { void F() { Color.Make(); } }", &csharp_native());
    assert!(names_in(&result, "F").is_empty());
}

// Pinned (extractStaticMemberRef 6812-6833, the simple-receiver rule): a nested receiver `util.Color` is not an
// identifier, and its own head `util` is lowercase, so nothing is referenced. Guard: nothing is emitted today either.
#[test]
fn guard_recovery_u3_csharp_lowercase_and_nested_receivers_reference_nothing() {
    let result = extract_checked(
        "src/C.cs",
        "class C { void F() { var c = util.Color.Red; } }",
        &csharp_native(),
    );
    assert!(names_in(&result, "F").is_empty());
}

// Pinned (MEMBER_ACCESS_TYPES navigation_expression 372, extractStaticMemberRef 6803-6833): a Kotlin enum value read
// references the capitalized receiver; the callee `Color.make` of a call is skipped.
#[test]
fn recovery_u3_kotlin_enum_value_read_references_the_type_and_skips_callees() {
    let result = extract_checked("src/test.kt", "fun f() { Color.make(); val c = Color.RED }", &kotlin());
    assert_eq!(references_in(&result, "f"), [("Color", 1, 32)]);
}

// Pinned (extractStaticMemberRef 6824-6826, the Swift prefix peel through peelSwiftCallWrappers 520-528):
// `!Config.shared.isOn` binds the prefix to the head, so the head `Config` is referenced once, at its own position.
#[test]
fn recovery_u3_swift_value_read_through_a_prefix_operator_references_the_head() {
    let result = extract_checked("src/test.swift", "func f() { let v = !Config.shared.isOn }", &swift());
    assert_eq!(references_in(&result, "f"), [("Config", 1, 20)]);
}

// Pinned (MEMBER_ACCESS_TYPES field_access 370, extractStaticMemberRef 6812-6833): a Java static field read
// references its capitalized object.
#[test]
fn recovery_u3_java_field_access_references_the_capitalized_object() {
    let result = extract_checked("src/Test.java", "class C { void f() { int x = Color.RED; } }", &java_native());
    assert_eq!(names_in(&result, "f"), ["Color"]);
}

// Pinned (extractStaticMemberRef 6803-6833): in `Outer.Inner.CONST` only the inner access has an identifier
// receiver, so `Outer` is referenced once; in the call `Outer.Inner.make()` the access `Outer.Inner` starts where the
// call's first named child does, so it is a callee and references nothing.
#[test]
fn recovery_u3_java_nested_access_references_the_head_and_a_callee_access_does_not() {
    let result = extract_checked(
        "src/Test.java",
        "class C { void f() { Outer.Inner.make(); int x = Outer.Inner.CONST; } }",
        &java_native(),
    );
    assert_eq!(references_in(&result, "f"), [("Outer", 1, 49)]);
}

// Pinned (MEMBER_ACCESS_TYPES class_constant_access_expression 374, the `name` receiver type at 6830): a PHP class
// constant read references the class.
#[test]
fn recovery_u3_php_class_constant_read_references_the_class() {
    let native = Native {
        functions: &["function_definition"],
        ..Native::bound("php", Language::Php)
    };
    let result = extract_checked("src/test.php", "<?php function f() { $x = Suit::Hearts; }", &native);
    assert_eq!(names_in(&result, "f"), ["Suit"]);
}

// Pinned (MEMBER_ACCESS_TYPES field_expression 373 for Scala, extractStaticMemberRef 6803-6833): `Color.Red` references
// `Color`; the field expressions that are call callees and the nested `util.Color.Red` reference nothing.
#[test]
fn recovery_u3_scala_field_value_read_references_the_capitalized_receiver() {
    let native = Native {
        functions: &["function_definition"],
        ..Native::bound("scala", Language::Scala)
    };
    let result = extract_checked(
        "src/test.scala",
        "object O { def g = { Foo.create().bar(); list.map().filter(); val c = Color.Red; util.Color.Red } }",
        &native,
    );
    assert_eq!(references_in(&result, "g"), [("Color", 1, 70)]);
}

// Pinned (extractStaticMemberRef 6780-6795, Rust path variants): a capitalized variant read references its enum; a
// call's callee `Mode::C(1)` is skipped, and a lowercase member `util::take` references nothing.
#[test]
fn recovery_u3_rust_path_variant_references_the_enum_and_skips_callees() {
    let native = Native {
        functions: &["function_item"],
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked(
        "src/test.rs",
        "fn f() { let m = Mode::A; let c = Mode::C(1); let t = util::take; }",
        &native,
    );
    assert_eq!(names_in(&result, "f"), ["Mode"]);
}

// Pinned (extractStaticMemberRef 6780-6795 with RUST_NON_MEMBER_PATH_PARENTS 404-407): `mode::Mode::B` references the
// segment before the member, at its own position; a struct pattern `Mode::D { .. }` references its enum; a struct
// literal `Mode::E { .. }` is not a pattern and references nothing; an associated const `Limits::MAX` is read the
// same way and is referenced.
#[test]
fn recovery_u3_rust_scoped_paths_and_patterns_reference_the_receiver_where_written() {
    let native = Native {
        functions: &["function_item"],
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked(
        "src/test.rs",
        "fn f() { let b = mode::Mode::B; match x { Mode::D { .. } => {} _ => {} } let s = Mode::E { x: 1 }; let k = Limits::MAX; }",
        &native,
    );
    assert_eq!(
        references_in(&result, "f"),
        [("Mode", 1, 23), ("Mode", 1, 42), ("Limits", 1, 107)]
    );
}

// Pinned (MEMBER_ACCESS_TYPES qualified_identifier 376, extractStaticMemberRef 6812-6833): a C++ scope that is a
// namespace_identifier is not a type-like receiver, so `Color::Red` references nothing. Guard: nothing is emitted
// today either.
#[test]
fn guard_recovery_u3_cpp_qualified_namespace_scope_references_nothing() {
    let result = extract_checked("src/test.cpp", "void f() { auto x = Color::Red; }", &c_family("cpp", Language::Cpp));
    assert!(names_in(&result, "f").is_empty());
}

/// The receiver type the pinned `getReceiverType` hook gives a `Self::` path inside `impl Mode`; asked of nothing else.
struct ImplOfMode;
impl LanguageHooks for ImplOfMode {
    fn receiver_type(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "scoped_identifier").then(|| "Mode".to_string())
    }
}

// Pinned (extractStaticMemberRef 6793-6794): a `Self::A` receiver is replaced by the hook's receiver type and
// referenced at the `Self` path; with no receiver type the empty text names nothing.
#[test]
fn recovery_u3_rust_self_variant_references_the_receiver_type_from_the_hook() {
    let source = "fn f() { let a = Self::A; }";
    let hooked = Native {
        functions: &["function_item"],
        hooks: Box::new(ImplOfMode),
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked("src/test.rs", source, &hooked);
    assert_eq!(references_in(&result, "f"), [("Mode", 1, 17)]);
    let plain = Native {
        functions: &["function_item"],
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked("src/test.rs", source, &plain);
    assert!(names_in(&result, "f").is_empty());
}

/// Dart writes a function's body as the next sibling of its signature (languages/dart.ts resolveBody 633-646). The
/// config carries no member-read hook, so the only references are the generic static-member pass's.
struct DartBody;
impl LanguageHooks for DartBody {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        if !matches!(node.kind(), "function_signature" | "method_signature") {
            return None;
        }
        node.next_named_sibling().filter(|n| n.kind() == "function_body")
    }
}

// Pinned (extractStaticMemberRef 6755-6766 with dartReceiverOf, languages/dart.ts 174-178): a value-read selector
// with no argument_part whose previous sibling is a capitalized identifier references that identifier where it is
// written. `.red` after `Color` does; `.size` after `obj` does not. In `Color.make()` the `.make` selector holds no
// argument_part (the `()` is its own selector), so the pin references `Color` there too, and the `()` selector is
// skipped.
#[test]
fn recovery_u3_dart_value_selector_references_the_capitalized_receiver() {
    let native = Native {
        functions: &["function_signature"],
        calls: &[],
        hooks: Box::new(DartBody),
        ..Native::bound("dart", Language::Dart)
    };
    let result = extract_checked(
        "src/test.dart",
        "void f() {\n  var c = Color.red;\n  var d = obj.size;\n  Color.make();\n}\n",
        &native,
    );
    assert_eq!(references_in(&result, "f"), [("Color", 2, 10), ("Color", 4, 2)]);
}

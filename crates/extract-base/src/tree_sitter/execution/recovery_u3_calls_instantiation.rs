// codechi:test rit
//! Test-only instantiation controls for native grammars (recovery U3): the constructor-field fallbacks of
//! extractInstantiation, the C++ `new` type, the Go composite literal gate and the Scala instance base type. Pins are
//! f2b04c92 src/extraction/tree-sitter.ts: extractInstantiation (6556-6643), INSTANTIATION_KINDS (423-430) and
//! scalaBaseTypeName (242-262). The shared constructor-name normalization already follows these spans, so most cases
//! are guards; the Scala base-type null is the case it misses.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{c_family, edges_in};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;

fn instantiates_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    edges_in(result, owner, EdgeKind::Instantiates)
}

// Pinned (extractInstantiation 6563-6568, the constructor, type, name, first-named-child fallbacks): a PHP `new`
// expression with no constructor, type or name field takes the class from its first named child.
#[test]
fn guard_recovery_u3_php_new_takes_the_class_through_the_constructor_fallbacks() {
    let native = Native {
        functions: &["function_definition"],
        instantiations: &["object_creation_expression"],
        ..Native::bound("php", Language::Php)
    };
    let result = extract_checked(
        "src/test.php",
        "<?php function f() { $w = new Widget(1); }",
        &native,
    );
    assert_eq!(instantiates_in(&result, "f"), ["Widget"]);
}

// Pinned (extractInstantiation 6563-6565, the `type` field): a C++ `new` expression names its type field, the bare
// class.
#[test]
fn guard_recovery_u3_cpp_new_expression_instantiates_its_type_field() {
    let native = Native {
        instantiations: &["new_expression"],
        ..c_family("cpp", Language::Cpp)
    };
    let result = extract_checked("src/test.cpp", "void f() { auto p = new Widget(1); }", &native);
    assert_eq!(instantiates_in(&result, "f"), ["Widget"]);
}

// Pinned (extractInstantiation 6612-6634): a qualified or template C++ `new` type drops its template arguments and
// keeps only the last segment, `ns::Box<int>` names `Box`.
#[test]
fn guard_recovery_u3_cpp_new_drops_the_namespace_and_template_arguments() {
    let native = Native {
        instantiations: &["new_expression"],
        ..c_family("cpp", Language::Cpp)
    };
    let result = extract_checked("src/test.cpp", "void f() { auto p = new ns::Box<int>(1); }", &native);
    assert_eq!(instantiates_in(&result, "f"), ["Box"]);
}

// Pinned (extractInstantiation 6576-6590, Go composite literals): a named type and a package-qualified type
// instantiate, the package kept; a slice, a map and a generic instance do not, since only a type_identifier or
// qualified_type passes the gate.
#[test]
fn guard_recovery_u3_go_composite_literals_name_named_types_only() {
    let native = Native {
        functions: &["function_declaration"],
        instantiations: &["composite_literal"],
        ..Native::bound("go", Language::Go)
    };
    let result = extract_checked(
        "src/test.go",
        "package p\nfunc f() { _ = Widget{}; _ = pkg.Widget{}; _ = []Widget{}; _ = map[string]int{}; _ = Box[int]{} }\n",
        &native,
    );
    assert_eq!(instantiates_in(&result, "f"), ["Widget", "pkg.Widget"]);
}

// Pinned (extractInstantiation 6596-6598 with scalaBaseTypeName 242-262): a Scala instance expression reduces a
// generic qualified parent to its last segment, `new pkg.Monoid[Int] { }` names `Monoid`.
#[test]
fn guard_recovery_u3_scala_instance_expression_names_the_base_type_of_a_qualified_generic_parent() {
    let native = Native {
        functions: &["function_definition"],
        instantiations: &["instance_expression"],
        ..Native::bound("scala", Language::Scala)
    };
    let result = extract_checked(
        "src/test.scala",
        "object O { def f = new pkg.Monoid[Int] { } }",
        &native,
    );
    assert_eq!(instantiates_in(&result, "f"), ["Monoid"]);
}

// Pinned (extractInstantiation 6596-6598 with scalaBaseTypeName 245-247): a plain Scala `new Widget(1)` names its type.
#[test]
fn guard_recovery_u3_scala_plain_instance_expression_names_its_type() {
    let native = Native {
        functions: &["function_definition"],
        instantiations: &["instance_expression"],
        ..Native::bound("scala", Language::Scala)
    };
    let result = extract_checked("src/test.scala", "object O { def g = new Widget(1) }", &native);
    assert_eq!(instantiates_in(&result, "g"), ["Widget"]);
}

// Pinned (extractInstantiation 6612-6634): Java and C# constructor types drop their type arguments and their
// qualifier, `new Foo<>()` -> `Foo`, `new a.b.Bar()` -> `Bar`, `new Ns.Foo()` -> `Foo`, `new List<int>()` -> `List`.
#[test]
fn guard_recovery_u3_java_and_csharp_new_name_the_bare_class() {
    let java = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["method_invocation"],
        instantiations: &["object_creation_expression"],
        ..Native::bound("java", Language::Java)
    };
    let result = extract_checked("src/C.java", "class C { void f() { new Foo<>(); new a.b.Bar(); } }", &java);
    assert_eq!(instantiates_in(&result, "f"), ["Foo", "Bar"]);
    let csharp = Native {
        classes: &["class_declaration"],
        methods: &["method_declaration"],
        calls: &["invocation_expression"],
        instantiations: &["object_creation_expression"],
        ..Native::bound("csharp", Language::Csharp)
    };
    let result = extract_checked(
        "src/C.cs",
        "class C { void F() { var a = new Ns.Foo(); var b = new List<int>(); } }",
        &csharp,
    );
    assert_eq!(instantiates_in(&result, "F"), ["Foo", "List"]);
}

// Pinned (INSTANTIATION_KINDS 423-430 struct_expression; extractInstantiation 6563-6568 and 6612-6634): a Rust struct
// literal instantiates through its `name` field with the path dropped. No instantiation kind is configured: the pinned
// set is fixed. `Wrap::<u8> { .. }` is cut at its `<` to `Wrap::`, whose trailing segment is empty, so it names nothing.
#[test]
fn guard_recovery_u3_rust_struct_literals_instantiate_the_last_path_segment() {
    let native = Native {
        functions: &["function_item"],
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked(
        "src/test.rs",
        "fn f() { let a = Widget { n: 1 }; let b = m::Widget { n: 1 }; let c = Wrap::<u8> { v: 1 }; }",
        &native,
    );
    assert_eq!(instantiates_in(&result, "f"), ["Widget", "Widget"]);
}

// Pinned (extractInstantiation 6596-6607 with scalaBaseTypeName 260-262): an anonymous `new { val x = 1 }` has only a
// template_body, which holds no type_identifier child, so the base type is null and nothing is instantiated. The
// generic last-segment cut would name the body's text instead.
#[test]
fn recovery_u3_scala_anonymous_instance_without_a_parent_type_names_nothing() {
    let native = Native {
        functions: &["function_definition"],
        instantiations: &["instance_expression"],
        ..Native::bound("scala", Language::Scala)
    };
    let result = extract_checked("src/test.scala", "object O { def h = new { val x = 1 } }", &native);
    assert!(instantiates_in(&result, "h").is_empty());
}

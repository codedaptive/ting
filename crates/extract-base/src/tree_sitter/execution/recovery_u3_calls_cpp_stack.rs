// codechi:test zit
//! Test-only C++ stack and object-array construction controls (recovery U3). Each expectation is the pinned name from
//! f2b04c92 src/extraction/tree-sitter.ts: cppStackConstructions (6672-6729), cppObjectArray (6730-6734), and the
//! declaration caller in visitFunctionBody (7543-7560). A declaration names its constructor as `Type::Type/arity`,
//! the namespace kept and the template arguments dropped; an initialized one also instantiates the bare class.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::{c_family, edges_in};
use ::shared::EdgeKind;
use ::shared::Language;

fn cpp_native() -> Native {
    c_family("cpp", Language::Cpp)
}

// Pinned (cppStackConstructions 6698-6701 with the caller at 7543-7559): `Calculator calc(0)` instantiates the class
// and names the constructor with one argument.
#[test]
fn recovery_u3_cpp_stack_value_initialization_instantiates_and_names_the_constructor_arity() {
    let result = extract_checked("src/test.cpp", "void f() { Calculator calc(0); }", &cpp_native());
    assert_eq!(edges_in(&result, "f", EdgeKind::Instantiates), ["Calculator"]);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["Calculator::Calculator/1"]);
}

// Pinned (cppStackConstructions 6698-6700): a braced initializer list counts its elements, `Widget w{1, 2}` is arity 2.
#[test]
fn recovery_u3_cpp_stack_brace_initialization_counts_its_elements() {
    let result = extract_checked("src/test.cpp", "void f() { Widget w{1, 2}; }", &cpp_native());
    assert_eq!(edges_in(&result, "f", EdgeKind::Instantiates), ["Widget"]);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["Widget::Widget/2"]);
}

// Pinned (cppStackConstructions 6689-6692): a bare identifier declarator is default construction, arity 0, and it
// instantiates nothing because no value is given.
#[test]
fn recovery_u3_cpp_default_construction_is_arity_zero_and_instantiates_nothing() {
    let result = extract_checked("src/test.cpp", "void f() { Widget w; }", &cpp_native());
    assert!(edges_in(&result, "f", EdgeKind::Instantiates).is_empty());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["Widget::Widget/0"]);
}

// Pinned (cppStackConstructions 6672-6681 type gate, qualified and template types): `ns::Box<int> b(1)` names the
// bare class, and the constructor call keeps the namespace with the template arguments removed.
#[test]
fn recovery_u3_cpp_stack_namespace_and_template_types_keep_the_qualified_constructor() {
    let result = extract_checked("src/test.cpp", "void f() { ns::Box<int> b(1); }", &cpp_native());
    assert_eq!(edges_in(&result, "f", EdgeKind::Instantiates), ["Box"]);
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["ns::Box::Box/1"]);
}

// Pinned (cppStackConstructions 6675-6681 type gate and the extern return at 6688): a primitive, a sized specifier
// and an `extern` declaration construct no class. Guard: nothing is emitted today either.
#[test]
fn guard_recovery_u3_cpp_primitive_sized_and_extern_declarations_construct_nothing() {
    let result = extract_checked(
        "src/test.cpp",
        "void f() { int x(0); unsigned long y(0); extern Widget w; }",
        &cpp_native(),
    );
    assert!(edges_in(&result, "f", EdgeKind::Instantiates).is_empty());
    assert!(edges_in(&result, "f", EdgeKind::Calls).is_empty());
}

// Pinned (cppStackConstructions 6694-6696, pointer, reference and function declarators): `T* p{}`, `T& r{x}` and
// `T c()` construct nothing. Guard: nothing is emitted today either.
#[test]
fn guard_recovery_u3_cpp_pointer_reference_and_function_declarators_construct_nothing() {
    let result = extract_checked(
        "src/test.cpp",
        "void f() { Widget *p{}; Widget &r{x}; Widget c(); }",
        &cpp_native(),
    );
    assert!(edges_in(&result, "f", EdgeKind::Instantiates).is_empty());
    assert!(edges_in(&result, "f", EdgeKind::Calls).is_empty());
}

// Pinned (cppStackConstructions 6700-6718 with cppObjectArray 6730-6734): a braced object array counts each braced
// element, `Widget arr[2] = {{1, 2}, {3}}` yields arity 2 then 1, with no extra default for the full bound.
#[test]
fn recovery_u3_cpp_object_array_counts_each_braced_element() {
    let result = extract_checked(
        "src/test.cpp",
        "void f() { Widget arr[2] = {{1, 2}, {3}}; }",
        &cpp_native(),
    );
    assert_eq!(edges_in(&result, "f", EdgeKind::Instantiates), ["Widget"]);
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["Widget::Widget/2", "Widget::Widget/1"]
    );
}

// Pinned (cppStackConstructions 6713-6717): a bound larger than the braced elements default-constructs one more
// element, `Widget arr[3] = {{1}, {2}}` adds arity 0.
#[test]
fn recovery_u3_cpp_object_array_default_constructs_the_unbraced_bound() {
    let result = extract_checked(
        "src/test.cpp",
        "void f() { Widget arr[3] = {{1}, {2}}; }",
        &cpp_native(),
    );
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["Widget::Widget/1", "Widget::Widget/1", "Widget::Widget/0"]
    );
}

// Pinned (cppStackConstructions 6689-6692 with cppObjectArray 6730-6734): a bare object array with no initializer
// default-constructs once.
#[test]
fn recovery_u3_cpp_bare_object_array_default_constructs_once() {
    let result = extract_checked("src/test.cpp", "void f() { Widget arr[4]; }", &cpp_native());
    assert!(edges_in(&result, "f", EdgeKind::Instantiates).is_empty());
    assert_eq!(edges_in(&result, "f", EdgeKind::Calls), ["Widget::Widget/0"]);
}

// Pinned (cppStackConstructions 6696): `Widget *arr[2] = {a, b}` parses as an init_declarator whose declarator is a
// pointer_declarator around the array, so it is skipped before `instantiates` is set: neither the class nor a
// constructor is named. Guard: nothing is emitted today either.
#[test]
fn guard_recovery_u3_cpp_pointer_array_constructs_nothing() {
    let result = extract_checked(
        "src/test.cpp",
        "void f(Widget a, Widget b) { Widget *arr[2] = {a, b}; }",
        &cpp_native(),
    );
    assert!(edges_in(&result, "f", EdgeKind::Instantiates).is_empty());
    assert!(edges_in(&result, "f", EdgeKind::Calls).is_empty());
}

// Pinned (visitFunctionBody 7543-7560, ordering): the constructor reference for the declaration is pushed before the
// children are visited, so the argument call `make` follows it. `calc(make(1))` is used because `calc(make())` parses
// as a function declarator (the most vexing parse), which constructs nothing.
#[test]
fn recovery_u3_cpp_stack_constructor_reference_precedes_the_argument_call() {
    let result = extract_checked("src/test.cpp", "void f() { Calculator calc(make(1)); }", &cpp_native());
    assert_eq!(
        edges_in(&result, "f", EdgeKind::Calls),
        ["Calculator::Calculator/1", "make"]
    );
}

// Pinned (cppStackConstructions 6694-6696 on the most vexing parse): `Calculator calc(make())` is a function
// declarator, so it constructs nothing and its `make()` is a parameter, not a call. Guard: nothing is emitted today.
#[test]
fn guard_recovery_u3_cpp_most_vexing_parse_constructs_and_calls_nothing() {
    let result = extract_checked("src/test.cpp", "void f() { Calculator calc(make()); }", &cpp_native());
    assert!(edges_in(&result, "f", EdgeKind::Instantiates).is_empty());
    assert!(edges_in(&result, "f", EdgeKind::Calls).is_empty());
}

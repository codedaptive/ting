// codechi:test zit
//! Recovery U2, dispatch sweep: the parts of the pinned Swift member-property rung (f2b04c92 tree-sitter.ts:1859-1932)
//! that recovery_u2_type_names.rs does not assert: a protocol property requirement, the dependencies a property gives
//! its enclosing type (its wrapper, its declared type, a metatype in the wrapper's arguments), and the language gate.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn swift_classes() -> Native {
    let mut native = Native::new("swift", Language::Swift);
    native.classes = &["class_declaration"];
    native
}

// Guard (tree-sitter.ts:1859-1863, 1867-1879, 321-323): a protocol's property requirement (`{ get }`) inside the
// protocol is a computed property, so it is a Property.
#[test]
fn guard_recovery_u2_a_swift_protocol_property_requirement_is_a_property() {
    let mut native = Native::new("swift", Language::Swift);
    native.interfaces = &["protocol_declaration"];
    let result = extract_checked("src/P.swift", "protocol P { var x: Int { get } }", &native);
    assert_eq!(kinds_named(&result, "x"), [NodeKind::Property]);
}

// Guard (tree-sitter.ts:1893, 7059-7148): a property wrapper decorates the enclosing type.
#[test]
fn guard_recovery_u2_a_swift_property_wrapper_decorates_the_enclosing_type() {
    let result = extract_checked("src/A.swift", "class A { @Published var w: Int = 1 }", &swift_classes());
    assert_eq!(refs_from(&result, "A", EdgeKind::Decorates), ["Published"]);
}

// Guard (tree-sitter.ts:1894, 8601-8610): a property's declared type is a reference of the enclosing type.
#[test]
fn guard_recovery_u2_a_swift_property_type_is_a_reference_of_the_enclosing_type() {
    let result = extract_checked("src/A.swift", "class A { var w: Widget }", &swift_classes());
    assert_eq!(refs_from(&result, "A", EdgeKind::References), ["Widget"]);
}

// Guard (tree-sitter.ts:1895-1913, 6746-6834): a metatype in a wrapper's arguments (`Pivot.self`) is a reference of
// the enclosing type, so a model reached only through the wrapper is not orphaned.
#[test]
fn guard_recovery_u2_a_swift_wrapper_argument_metatype_is_a_reference_of_the_enclosing_type() {
    let result = extract_checked(
        "src/A.swift",
        "class A { @Siblings(through: Pivot.self) var p: Int = 1 }",
        &swift_classes(),
    );
    assert!(refs_from(&result, "A", EdgeKind::References).contains(&"Pivot"));
}

// Guard (tree-sitter.ts:1859-1863): the rung is Swift only, so a Kotlin property in a class, with nothing mapped for
// it, mints no node.
#[test]
fn guard_recovery_u2_a_kotlin_property_in_a_class_takes_no_swift_property_rung() {
    let mut native = Native::new("kotlin", Language::Kotlin);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/A.kt", "class A {\n    val x = 1\n}\n", &native);
    assert!(kinds_named(&result, "x").is_empty());
}

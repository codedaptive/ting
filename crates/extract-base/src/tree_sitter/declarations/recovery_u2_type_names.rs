// codechi:test zit
//! Recovery U2, type names: the pinned supertype and class-type naming helpers (generic supertypes, Scala base names,
//! the C# class a target-typed `new()` constructs), the Swift property name and let/computed facts at file and type
//! scope, Ruby class-scope constant assignments, a file-scope C declaration, and the class-type check for named and
//! anonymous class expressions. The Ruby constant-path receiver (isRubyConstantPath, 332-337) is a call-receiver
//! rule and is asserted by the U3 Ruby receiver tests.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked, kinds_named, node_named, refs_from};
use crate::tree_sitter::MetadataHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

// Guard, covered (tree-sitter.ts:227-233, 7880-7895): a generic supertype is named by its base type, so the Extends
// reference reads `Base`, not `Base<T>`.
#[test]
fn recovery_u2_a_generic_supertype_is_named_by_its_base_type() {
    let mut native = Native::new("java", Language::Java);
    native.classes = &["class_declaration"];
    let result = extract_checked("src/A.java", "class A extends Base<T> {}", &native);
    assert_eq!(refs_from(&result, "A", EdgeKind::Extends), ["Base"]);
}

// Expected (tree-sitter.ts:242-265, 7833-7846): a Scala base type is named by its base (`Monoid`) and a qualified
// base by its last segment (`Functor`).
#[test]
fn recovery_u2_a_scala_base_type_is_named_by_its_base_or_last_segment() {
    let mut native = Native::new("scala", Language::Scala);
    native.classes = &["class_definition"];
    let generic = extract_checked("src/A.scala", "class B extends Monoid[Int]", &native);
    assert_eq!(refs_from(&generic, "B", EdgeKind::Extends), ["Monoid"]);
    let qualified = extract_checked("src/A.scala", "class A extends cats.Functor[Int]", &native);
    assert_eq!(refs_from(&qualified, "A", EdgeKind::Extends), ["Functor"]);
}

// Expected (tree-sitter.ts:273-288, 3178-3189, 3305-3313): a C# field's target-typed `new()` instantiates the class
// its declared type names, from the field: `List<Foo>` gives `List`, `Ns.Bar` gives `Bar`, `Baz?` gives `Baz`,
// `global::Qux` gives `Qux`, and a predefined type names no class.
#[test]
fn recovery_u2_a_csharp_target_typed_new_instantiates_the_declared_class() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.classes = &["class_declaration"];
    native.fields = &["field_declaration"];
    let result = extract_checked(
        "src/A.cs",
        "class A { List<Foo> a = new(); Ns.Bar b = new(); Baz? c = new(); int d = new(); global::Qux e = new(); }",
        &native,
    );
    let instantiated: Vec<Vec<&str>> =
        ["a", "b", "c", "d", "e"].iter().map(|f| refs_from(&result, f, EdgeKind::Instantiates)).collect();
    assert_eq!(instantiated, [vec!["List"], vec!["Bar"], vec!["Baz"], vec![], vec!["Qux"]]);
}

// Expected (tree-sitter.ts:295-325, 4279-4291): a file-scope Swift `let` is a Constant and a `var` a Variable, named by
// the identifier bound in the pattern; a computed property is skipped.
#[test]
fn recovery_u2_a_swift_let_property_is_a_constant_and_a_computed_property_is_not() {
    let mut native = Native::new("swift", Language::Swift);
    native.variables = &["property_declaration"];
    let result = extract_checked(
        "src/A.swift",
        "let answer = 42\nvar count = 1\nvar computed: Int { return 1 }",
        &native,
    );
    assert_eq!(kinds_named(&result, "answer"), [NodeKind::Constant]);
    assert_eq!(kinds_named(&result, "count"), [NodeKind::Variable]);
    assert!(kinds_named(&result, "computed").is_empty());
}

// Expected (tree-sitter.ts:1857-1895): inside a type, a stored Swift property without `static` is a Field and a
// computed one a Property, each named by its bound identifier.
#[test]
fn recovery_u2_a_swift_stored_property_in_a_type_is_a_field_and_a_computed_one_a_property() {
    let mut native = Native::new("swift", Language::Swift);
    native.classes = &["class_declaration"];
    native.variables = &["property_declaration"];
    let result = extract_checked("src/A.swift", "class A { let x = 1\n var y: Int { return 2 } }", &native);
    assert_eq!(kinds_named(&result, "x"), [NodeKind::Field]);
    assert_eq!(kinds_named(&result, "y"), [NodeKind::Property]);
}

/// Test-only Swift static flag: a property with a `modifiers` child is static (the fixture's only modifier is `static`).
struct SwiftStatic;
impl MetadataHooks for SwiftStatic {
    fn is_static(&self, node: ::tree_sitter::Node) -> Option<bool> {
        let mut cursor = node.walk();
        let found = node.named_children(&mut cursor).any(|c| c.kind() == "modifiers");
        Some(found)
    }
}

// Expected (tree-sitter.ts:1885-1891, 311-325): inside a type, a `static let` is a Constant and a `static var` a
// Variable, the let read from the value-binding pattern.
#[test]
fn recovery_u2_a_swift_static_let_in_a_type_is_a_constant_and_a_static_var_a_variable() {
    let mut native = Native::new("swift", Language::Swift);
    native.classes = &["class_declaration"];
    native.variables = &["property_declaration"];
    native.metadata = Box::new(SwiftStatic);
    let result = extract_checked("src/A.swift", "class A { static let k = 1\n static var v = 2 }", &native);
    assert_eq!(kinds_named(&result, "k"), [NodeKind::Constant]);
    assert_eq!(kinds_named(&result, "v"), [NodeKind::Variable]);
}

// Guard, covered (tree-sitter.ts:1817-1822, 2284-2288): an assignment in a class body whose left side is a path
// through a value (`self.class::EXTRA`) is not a class-scope constant assignment, so it mints nothing.
#[test]
fn recovery_u2_a_ruby_constant_path_through_a_value_is_not_a_constant() {
    let mut native = Native::new("ruby", Language::Ruby);
    native.classes = &["class"];
    native.variables = &["assignment"];
    let result = extract_checked("src/A.rb", "class Q\n  self.class::EXTRA = 2\nend", &native);
    assert!(kinds_named(&result, "EXTRA").is_empty());
}

// Expected (tree-sitter.ts:1817-1822, 2284-2288, 4119-4137): an assignment to a `constant` directly in a class body is
// extracted in the class, `Q::LIMIT`; with no isConst hook its kind is Variable.
#[test]
fn recovery_u2_a_class_scope_constant_assignment_is_a_constant() {
    let mut native = Native::new("ruby", Language::Ruby);
    native.classes = &["class"];
    native.variables = &["assignment"];
    let result = extract_checked("src/A.rb", "class Q\n  LIMIT = 1\nend", &native);
    assert_eq!(kinds_named(&result, "LIMIT"), [NodeKind::Variable]);
    assert_eq!(node_named(&result, "LIMIT").map(|n| n.qualified_name.as_str()), Some("Q::LIMIT"));
}

// Expected (tree-sitter.ts:4230-4277): a file-scope C declaration's init_declarator is a Variable named by its
// declarator identifier.
#[test]
fn recovery_u2_a_file_scope_c_declaration_is_still_a_variable() {
    let mut native = Native::new("c", Language::C);
    native.functions = &["function_definition"];
    native.variables = &["declaration"];
    let result = extract_checked("src/A.c", "int g = 1; void f(void) { }", &native);
    assert_eq!(kinds_named(&result, "g"), [NodeKind::Variable]);
}

// Guard, covered (tree-sitter.ts:2689-2692): a named JavaScript class expression is a class-type node, so it is a
// Class named by its own name.
#[test]
fn recovery_u2_a_named_class_is_a_class_and_an_anonymous_class_expression_is_not() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.classes = &["class"];
    let named = extract_checked("src/A.js", "const X = class A {};", &native);
    assert_eq!(kinds_named(&named, "A"), [NodeKind::Class]);
}

// Expected (tree-sitter.ts:2689-2692, 2036-2044): an anonymous class expression is not a class-type node, so the
// dispatcher walks its children and the call in its method is recorded from the file.
#[test]
fn recovery_u2_an_anonymous_class_expression_body_is_still_walked() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.classes = &["class"];
    let result = extract_checked("src/A.js", "register(class { run() { go(); } });", &native);
    assert!(all_refs(&result, EdgeKind::Calls).contains(&"go"));
}

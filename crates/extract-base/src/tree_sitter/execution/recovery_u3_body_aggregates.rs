// codechi:test zit
//! Test-only native controls for aggregates declared inside executable bodies (recovery U3). Each expectation is the
//! pinned result from f2b04c92 src/extraction/tree-sitter.ts visitFunctionBody 7709-7734: a class-typed node takes
//! the kind classifyClassNode gives it, configured struct, union, enum and interface kinds take their own path, and
//! nothing else in a body is a declaration (no type-alias branch).

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

fn ts_native() -> Native {
    Native {
        functions: &["function_declaration"],
        classes: &["class_declaration"],
        methods: &["method_definition"],
        interfaces: &["interface_declaration"],
        enums: &["enum_declaration"],
        aliases: &["type_alias_declaration"],
        ..Native::bound("typescript", Language::Typescript)
    }
}

// Pinned (visitFunctionBody 7709-7717 class path, 7727-7734 enum and interface paths): a class, an interface and an
// enum declared in a function body are nodes of their own kinds, and the class's method owns its call.
#[test]
fn guard_recovery_u3_body_ts_class_interface_and_enum_in_a_body_keep_their_kinds() {
    let result = extract_checked(
        "src/test.ts",
        "function f() {\n  class Local { m() { g(); } }\n  interface Shape { x: number }\n  enum Color { Red }\n}\n",
        &ts_native(),
    );
    assert_eq!(kinds_named(&result, "Local"), [NodeKind::Class]);
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Method]);
    assert_eq!(kinds_named(&result, "Shape"), [NodeKind::Interface]);
    assert_eq!(kinds_named(&result, "Color"), [NodeKind::Enum]);
    assert_eq!(refs_from(&result, "m", EdgeKind::Calls), ["g"]);
    assert_eq!(refs_from(&result, "f", EdgeKind::Calls), Vec::<&str>::new());
}

// Pinned (visitFunctionBody 7709-7744: the only declaration branches are function, class, struct, union, enum and
// interface types): a type alias written inside a function body is not one of them, so it mints no node.
#[test]
fn recovery_u3_body_ts_type_alias_in_a_body_mints_no_node() {
    let result = extract_checked(
        "src/test.ts",
        "function f() {\n  type Alias = string;\n}\n",
        &ts_native(),
    );
    assert_eq!(kinds_named(&result, "f"), [NodeKind::Function]);
    assert_eq!(kinds_named(&result, "Alias"), Vec::<NodeKind>::new());
}

/// Mirrors the pinned Swift classifyClassNode (languages/swift.ts 158-166): the declaration keyword decides.
struct SwiftClassify;
impl LanguageHooks for SwiftClassify {
    fn classify_class(&self, node: Node) -> NodeKind {
        let keyword = (0..node.child_count())
            .filter_map(|i| node.child(i))
            .find_map(|c| match c.kind() {
                "struct" => Some(NodeKind::Struct),
                "enum" => Some(NodeKind::Enum),
                _ => None,
            });
        keyword.unwrap_or(NodeKind::Class)
    }
}

// Pinned (visitFunctionBody 7709-7716 with classifyClassNode): a Swift `struct`, `enum` and `class` in a function
// body all parse as class_declaration and take the kind their keyword classifies.
#[test]
fn guard_recovery_u3_body_swift_classified_declarations_take_their_kind() {
    let native = Native {
        functions: &["function_declaration"],
        classes: &["class_declaration"],
        hooks: Box::new(SwiftClassify),
        ..Native::bound("swift", Language::Swift)
    };
    let result = extract_checked(
        "src/test.swift",
        "func f() {\n  struct P {}\n  enum E { case a }\n  class K {}\n}\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "P"), [NodeKind::Struct]);
    assert_eq!(kinds_named(&result, "E"), [NodeKind::Enum]);
    assert_eq!(kinds_named(&result, "K"), [NodeKind::Class]);
}

/// Mirrors the pinned Scala classifyClassNode (languages/scala.ts 105-113).
struct ScalaClassify;
impl LanguageHooks for ScalaClassify {
    fn classify_class(&self, node: Node) -> NodeKind {
        match node.kind() {
            "trait_definition" => NodeKind::Trait,
            "object_definition" => NodeKind::Module,
            _ => NodeKind::Class,
        }
    }
}

// Pinned (visitFunctionBody 7714-7716, classification `trait` and `module`): a Scala trait in a body is a trait and
// an object is a module; a class stays a class.
#[test]
fn guard_recovery_u3_body_scala_trait_and_object_take_trait_and_module_kinds() {
    let native = Native {
        functions: &["function_definition"],
        classes: &["class_definition", "object_definition", "trait_definition"],
        hooks: Box::new(ScalaClassify),
        ..Native::bound("scala", Language::Scala)
    };
    let result = extract_checked(
        "src/test.scala",
        "def f(): Unit = {\n  trait T {}\n  object O {}\n  class C {}\n}\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "T"), [NodeKind::Trait]);
    assert_eq!(kinds_named(&result, "O"), [NodeKind::Module]);
    assert_eq!(kinds_named(&result, "C"), [NodeKind::Class]);
}

fn rust_trait_options() -> WalkerOptions {
    WalkerOptions {
        interface_kind: Some(NodeKind::Trait),
        ..WalkerOptions::default()
    }
}

// Pinned (visitFunctionBody 7719-7734 with rust.ts interfaceKind `trait`): a struct, union, enum and trait declared
// in a fn body take the struct, union, enum and trait kinds.
#[test]
fn guard_recovery_u3_body_rust_struct_union_enum_and_trait_keep_their_kinds() {
    let native = Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        unions: &["union_item"],
        enums: &["enum_item"],
        interfaces: &["trait_item"],
        walker_options: rust_trait_options,
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked(
        "src/test.rs",
        "fn f() {\n    struct S { x: u32 }\n    union U { a: u32 }\n    enum E { A }\n    trait T {}\n}\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct]);
    assert_eq!(kinds_named(&result, "U"), [NodeKind::Union]);
    assert_eq!(kinds_named(&result, "E"), [NodeKind::Enum]);
    assert_eq!(kinds_named(&result, "T"), [NodeKind::Trait]);
}

// codechi:test rit
//! Test-only native controls for supertype clauses (recovery U3). Each expectation is the pinned result from f2b04c92
//! src/extraction/tree-sitter.ts extractInheritance (7750-8199) on the language's own grammar: the reference kind,
//! the normalized name and, where the pin chooses a node other than the clause, the position.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, refs_from};
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// References of `kind` emitted from the single node named `owner`, as (name, line, column) in emission order.
fn refs_at<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<(&'a str, u32, u32)> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 1, "{owner} must be extracted exactly once before its references are read");
    result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect()
}

fn classes(grammar_id: &'static str, language: Language, classes: &'static [&'static str]) -> Native {
    Native {
        classes,
        ..Native::bound(grammar_id, language)
    }
}

// Pinned (extractInheritance 7924-7940, stripCppTemplateArgs languages/c-cpp.ts 373-383): each C++ base type links
// as `extends` with its template arguments stripped and its namespace kept; access specifiers are not bases.
#[test]
fn recovery_u3_cpp_base_classes_drop_access_specifiers_and_template_arguments() {
    let result = extract_checked(
        "src/test.cpp",
        "class D : public Base, private ns::Tpl<int>, Other<T> {};\n",
        &classes("cpp", Language::Cpp, &["class_specifier"]),
    );
    assert_eq!(kinds_named(&result, "D"), [NodeKind::Class]);
    assert_eq!(
        refs_from(&result, "D", EdgeKind::Extends),
        ["Base", "Other", "ns::Tpl"]
    );
}

/// Mirrors the pinned Go resolveTypeAliasKind (languages/go.ts 206-214): a type_spec over a struct or interface type.
struct GoTypeSpec;
impl LanguageHooks for GoTypeSpec {
    fn type_alias_kind(&self, node: Node, _source: &WalkSource<'_>) -> Option<NodeKind> {
        match node.child_by_field_name("type")?.kind() {
            "struct_type" => Some(NodeKind::Struct),
            "interface_type" => Some(NodeKind::Interface),
            _ => None,
        }
    }
}

fn go_native() -> Native {
    Native {
        aliases: &["type_spec"],
        hooks: Box::new(GoTypeSpec),
        ..Native::bound("go", Language::Go)
    }
}

// Pinned (extractInheritance 8009-8021 reached through field_declaration_list 8167, goEmbeddedTypeName
// languages/go.ts 61-67): an unnamed struct field embeds its type, at the type's position (`*` is a sibling token),
// a qualified type by its name; a named field, and a predeclared type other than `error`, embed nothing.
#[test]
fn recovery_u3_go_struct_embedding_links_each_embedded_type() {
    let result = extract_checked(
        "src/test.go",
        "package p\ntype DB struct {\n\t*Head\n\tQueryable\n\tsync.Mutex\n\tname string\n\terror\n\tint\n}\n",
        &go_native(),
    );
    assert_eq!(
        refs_at(&result, "DB", EdgeKind::Extends),
        [("Head", 3, 2), ("Queryable", 4, 1), ("Mutex", 5, 6), ("error", 7, 1)]
    );
}

// Pinned (extractInheritance 7988-8000): a Go interface element holding one named type embeds it; a union, an
// underlying `~T` type and a lone basic type are type-set constraints and embed nothing.
#[test]
fn recovery_u3_go_interface_embedding_links_named_types_but_not_type_sets() {
    let result = extract_checked(
        "src/test.go",
        "package p\ntype R interface {\n\tIRoutes\n\tio.Reader\n\tGroup()\n}\ntype N interface {\n\t~int | float64\n}\ntype M interface {\n\tint64\n}\n",
        &go_native(),
    );
    for name in ["R", "N", "M"] {
        assert_eq!(kinds_named(&result, name).len(), 1, "{name} must be extracted");
    }
    assert_eq!(refs_from(&result, "R", EdgeKind::Extends), ["IRoutes", "Reader"]);
    assert_eq!(refs_from(&result, "N", EdgeKind::Extends), Vec::<&str>::new());
    assert_eq!(refs_from(&result, "M", EdgeKind::Extends), Vec::<&str>::new());
}

// Pinned (extractInheritance 7833-7847, scalaBaseTypeName 242-262): a Scala extends clause links every supertype in
// its `with` chain by its base name: `B[Int]` is `B`, `d.E` is `E`.
#[test]
fn recovery_u3_scala_extends_links_every_with_supertype_by_base_name() {
    let result = extract_checked(
        "src/test.scala",
        "class A extends B[Int] with C with d.E\n",
        &classes("scala", Language::Scala, &["class_definition"]),
    );
    assert_eq!(refs_from(&result, "A", EdgeKind::Extends), ["B", "C", "E"]);
}

/// Mirrors the pinned Dart resolveName for a mixin application (languages/dart.ts 728-733).
struct DartMixinApplicationName;
impl LanguageHooks for DartMixinApplicationName {
    fn resolve_name(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let mut cursor = node.walk();
        let application = node
            .named_children(&mut cursor)
            .find(|c| c.kind() == "mixin_application_class")?;
        let mut inner = application.walk();
        let id = application
            .named_children(&mut inner)
            .find(|c| c.kind() == "identifier")?;
        Some(source.node_text(id).to_string())
    }
}

fn dart_classes() -> Native {
    Native {
        classes: &["class_definition"],
        calls: &[],
        hooks: Box::new(DartMixinApplicationName),
        ..Native::bound("dart", Language::Dart)
    }
}

// Pinned (extractInheritance 7855-7879, then 7942-7964 for `interfaces`): a Dart superclass links its base type as
// `extends` and each `with` mixin as `implements`; the implemented interfaces follow as `implements`.
#[test]
fn recovery_u3_dart_superclass_mixins_are_implements_and_the_base_extends() {
    let result = extract_checked(
        "src/test.dart",
        "class C extends Base with M1, M2 implements I, J {}\n",
        &dart_classes(),
    );
    assert_eq!(refs_from(&result, "C", EdgeKind::Extends), ["Base"]);
    assert_eq!(
        refs_from(&result, "C", EdgeKind::Implements),
        ["I", "J", "M1", "M2"]
    );
}

// Pinned (extractInheritance 7855-7879): `class W with M3` has only mixins, so it extends nothing and implements M3.
#[test]
fn recovery_u3_dart_mixins_only_class_extends_nothing() {
    let result = extract_checked("src/test.dart", "class W with M3 {}\n", &dart_classes());
    assert_eq!(refs_from(&result, "W", EdgeKind::Extends), Vec::<&str>::new());
    assert_eq!(refs_from(&result, "W", EdgeKind::Implements), ["M3"]);
}

// Pinned (extractInheritance 7803-7818): a mixin application `class A = B with M implements I;` extends its base and
// implements each mixin and interface.
#[test]
fn recovery_u3_dart_mixin_application_extends_base_and_implements_mixins() {
    let result = extract_checked(
        "src/test.dart",
        "class A = B with M implements I;\n",
        &dart_classes(),
    );
    assert_eq!(kinds_named(&result, "A"), [NodeKind::Class]);
    assert_eq!(refs_from(&result, "A", EdgeKind::Extends), ["B"]);
    assert_eq!(refs_from(&result, "A", EdgeKind::Implements), ["I", "M"]);
}

// Pinned (extractInheritance 7942-7964 with supertypeName 227-233), mirrored as written: Dart's `interfaces` keeps a
// generic's `type_arguments` as a sibling of its type identifier, and the pin takes every named child, so
// `implements I, J<T>` links I, J and the arguments' own text `<T>`, each at its own position.
#[test]
fn guard_recovery_u3_dart_interfaces_link_every_named_child_including_type_arguments() {
    let result = extract_checked("src/test.dart", "class C implements I, J<T> {}\n", &dart_classes());
    assert_eq!(
        refs_at(&result, "C", EdgeKind::Implements),
        [("I", 1, 19), ("J", 1, 22), ("<T>", 1, 23)]
    );
}

fn dart_extension_options() -> WalkerOptions {
    WalkerOptions {
        extra_class_types: &["extension_declaration"],
        ..WalkerOptions::default()
    }
}

// Pinned (extractInheritance 7790-7794, pushDartTypeRefs languages/dart.ts 26-43): the type an extension is `on` is
// a `references` dependency of the extension, not a supertype.
#[test]
fn recovery_u3_dart_extension_on_type_is_a_reference_not_a_supertype() {
    let native = Native {
        calls: &[],
        walker_options: dart_extension_options,
        ..Native::bound("dart", Language::Dart)
    };
    let result = extract_checked("src/test.dart", "extension ReportX on Report {}\n", &native);
    assert_eq!(refs_at(&result, "ReportX", EdgeKind::References), [("Report", 1, 21)]);
    assert_eq!(refs_from(&result, "ReportX", EdgeKind::Extends), Vec::<&str>::new());
}

// Pinned (extractInheritance 8107-8125): each Kotlin delegation specifier links as `extends` by its type identifier,
// through a constructor invocation `Bar()` and without a generic's arguments.
#[test]
fn recovery_u3_kotlin_delegation_specifiers_link_by_type_identifier() {
    let result = extract_checked(
        "src/test.kt",
        "class Foo : Bar(), Baz, Qux<Int> {}\n",
        &classes("kotlin", Language::Kotlin, &["class_declaration"]),
    );
    assert_eq!(
        refs_at(&result, "Foo", EdgeKind::Extends),
        [("Bar", 1, 12), ("Baz", 1, 19), ("Qux", 1, 24)]
    );
}

// Pinned (extractInheritance 8112-8115, mirrored as written): a dotted user_type links by its FIRST type identifier,
// directly (`a.Qux` -> `a`) and through a constructor invocation (`b.c.Bar()` -> `b`), at that identifier.
#[test]
fn recovery_u3_kotlin_dotted_supertypes_link_by_their_first_type_identifier() {
    let result = extract_checked(
        "src/test.kt",
        "class Foo : a.Qux, b.c.Bar()\n",
        &classes("kotlin", Language::Kotlin, &["class_declaration"]),
    );
    assert_eq!(
        refs_at(&result, "Foo", EdgeKind::Extends),
        [("a", 1, 12), ("b", 1, 19)]
    );
}

// Pinned (extractInheritance 8108-8111): `I by impl` parses as an explicit_delegation inside the specifier, which is
// neither a direct user_type nor a constructor_invocation, so the delegation links nothing.
#[test]
fn guard_recovery_u3_kotlin_by_delegation_links_nothing() {
    let result = extract_checked(
        "src/test.kt",
        "class Foo : I by impl\n",
        &classes("kotlin", Language::Kotlin, &["class_declaration"]),
    );
    assert_eq!(kinds_named(&result, "Foo"), [NodeKind::Class]);
    assert_eq!(refs_from(&result, "Foo", EdgeKind::Extends), Vec::<&str>::new());
}

// Pinned (extractInheritance 8135-8147): a Swift inheritance entry joins its type identifiers with `.`, drops the
// generic arguments, and sits at the user_type's position.
#[test]
fn recovery_u3_swift_inheritance_keeps_the_dotted_path_without_arguments() {
    let result = extract_checked(
        "src/test.swift",
        "class A: Kit.Runner<Int>, B {}\n",
        &classes("swift", Language::Swift, &["class_declaration"]),
    );
    assert_eq!(
        refs_at(&result, "A", EdgeKind::Extends),
        [("Kit.Runner", 1, 9), ("B", 1, 26)]
    );
}

// Pinned (extractInheritance 8087-8103): a C# generic base is named by its identifier; a qualified base keeps its
// full text.
#[test]
fn recovery_u3_csharp_generic_base_is_named_by_its_identifier() {
    let result = extract_checked(
        "src/test.cs",
        "class C : ClientBase<T>, Ns.IFoo {}\n",
        &classes("csharp", Language::Csharp, &["class_declaration"]),
    );
    assert_eq!(kinds_named(&result, "C"), [NodeKind::Class]);
    assert_eq!(
        refs_from(&result, "C", EdgeKind::Extends),
        ["ClientBase", "Ns.IFoo"]
    );
}

// Pinned (extractInheritance 8037-8050, higher_ranked_trait_bound): `for<'de> Deserialize<'de>` links the generic's
// type identifier, at that identifier's position, beside a plain supertrait.
#[test]
fn recovery_u3_rust_higher_ranked_supertrait_links_its_trait_name() {
    let native = Native {
        interfaces: &["trait_item"],
        ..Native::bound("rust", Language::Rust)
    };
    let result = extract_checked(
        "src/test.rs",
        "trait Sub: for<'de> Deserialize<'de> + Super {}\n",
        &native,
    );
    assert_eq!(
        refs_at(&result, "Sub", EdgeKind::Extends),
        [("Deserialize", 1, 20), ("Super", 1, 39)]
    );
}

// Pinned (extractInheritance 7883-7896 and 7942-7964 with supertypeName 227-233): Java superclass, interface
// `extends` and `implements` lists read through `type_list`, each generic by its base name.
#[test]
fn guard_recovery_u3_java_type_lists_link_each_supertype_by_base_name() {
    let result = extract_checked(
        "src/Test.java",
        "class A extends B<T> implements I<T>, J {}\ninterface X extends Y, Z<T> {}\n",
        &Native {
            interfaces: &["interface_declaration"],
            ..classes("java", Language::Java, &["class_declaration"])
        },
    );
    assert_eq!(refs_from(&result, "A", EdgeKind::Extends), ["B"]);
    assert_eq!(refs_from(&result, "A", EdgeKind::Implements), ["I", "J"]);
    assert_eq!(refs_from(&result, "X", EdgeKind::Extends), ["Y", "Z"]);
}

// Pinned (extractInheritance 8151-8169): JavaScript's class_heritage holds the bare superclass; only an identifier
// links, so a member path or a mixin call links nothing.
#[test]
fn guard_recovery_u3_js_heritage_links_only_a_bare_identifier() {
    let result = extract_checked(
        "src/test.js",
        "class Foo extends Bar {}\nclass Mid extends ns.Base {}\nclass Mix extends mixin(A) {}\n",
        &classes("javascript", Language::Javascript, &["class_declaration"]),
    );
    assert_eq!(refs_from(&result, "Foo", EdgeKind::Extends), ["Bar"]);
    assert_eq!(refs_from(&result, "Mid", EdgeKind::Extends), Vec::<&str>::new());
    assert_eq!(refs_from(&result, "Mix", EdgeKind::Extends), Vec::<&str>::new());
}

// Pinned (extractInheritance 7820-7896 base_clause, 7942-7964 class_interface_clause): a PHP class extends its base
// clause's first name and implements each listed interface.
#[test]
fn guard_recovery_u3_php_base_and_interface_clauses_link_their_names() {
    let result = extract_checked(
        "src/test.php",
        "<?php\nclass A extends B implements I, J {}\n",
        &classes("php", Language::Php, &["class_declaration"]),
    );
    assert_eq!(refs_from(&result, "A", EdgeKind::Extends), ["B"]);
    assert_eq!(refs_from(&result, "A", EdgeKind::Implements), ["I", "J"]);
}

// Pinned (extractInheritance 7820-7896 superclass, namedChild(0) text): a Ruby superclass written as a scope path
// keeps the whole path.
#[test]
fn guard_recovery_u3_ruby_superclass_keeps_its_scope_path() {
    let result = extract_checked(
        "src/test.rb",
        "class A < Base::Thing\nend\n",
        &Native {
            calls: &["call"],
            ..classes("ruby", Language::Ruby, &["class"])
        },
    );
    assert_eq!(refs_from(&result, "A", EdgeKind::Extends), ["Base::Thing"]);
}

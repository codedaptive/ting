// codechi:test zit
//! Sibling tests for `inheritance_links` (f2b04c92 tree-sitter.ts extractInheritance 7750-8170, the per-child clauses
//! 7797-8158) on each language's native declaration.

use super::inheritance_links;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;

use ::shared::EdgeKind::Extends;
use ::shared::EdgeKind::Implements;
use crate::tree_sitter::WalkSource;

fn find_text<'t>(node: Node<'t>, kind: &str, text: &str, source: &str) -> Option<Node<'t>> {
    if node.kind() == kind && &source[node.byte_range()] == text {
        return Some(node);
    }
    node.named_children(&mut node.walk()).find_map(|n| find_text(n, kind, text, source))
}

/// Each link's name, kind and position node kind for the child of `kind` written as `text`, under `parent` (the
/// child's own parent when none is given).
fn links_under(
    grammar: &str,
    language: Language,
    source: &str,
    (kind, text): (&str, &str),
    parent: Option<&str>,
) -> Vec<(String, EdgeKind, String)> {
    let mut answer: Option<Vec<(String, EdgeKind, String)>> = None;
    with_syntax(grammar, source, |root| {
        let child = find_text(root, kind, text, source).expect("the fixture writes the clause");
        let parent_kind = parent.or_else(|| child.parent().map(|p| p.kind())).unwrap_or_default();
        let links = inheritance_links(parent_kind, child, &WalkSource::utf8(source), language);
        answer = Some(links.into_iter().map(|(name, edge, at)| (name, edge, at.kind().to_string())).collect());
    });
    answer.expect("the fixture parsed")
}

/// Each link's name and kind for the child of `kind` written as `text`, under its own parent.
fn links(grammar: &str, language: Language, source: &str, kind: &str, text: &str) -> Vec<(String, EdgeKind)> {
    links_under(grammar, language, source, (kind, text), None)
        .into_iter()
        .map(|(name, edge, _)| (name, edge))
        .collect()
}

fn named(entries: &[(&str, EdgeKind)]) -> Vec<(String, EdgeKind)> {
    entries.iter().map(|(name, edge)| (name.to_string(), *edge)).collect()
}

// tree-sitter.ts:7801-7818: Dart `class A = B with M, N implements I, J;` extends `B`, implements the mixins and the
// interfaces.
#[test]
fn a_dart_mixin_application_links_base_mixins_and_interfaces() {
    let source = "class A = B with M, N implements I, J;";
    let found = links("dart", Language::Dart, source, "mixin_application_class", "A = B with M, N implements I, J;");
    let expected = [("B", Extends), ("M", Implements), ("N", Implements), ("I", Implements), ("J", Implements)];
    assert_eq!(found, named(&expected));
}

// tree-sitter.ts:7820-7896: an `extends_clause` names its first supertype; TypeScript's sits under `class_heritage`.
#[test]
fn an_extends_clause_extends_its_supertype() {
    let source = "class Foo extends B {}";
    let found = links("typescript", Language::Typescript, source, "extends_clause", "extends B");
    assert_eq!(found, named(&[("B", Extends)]));
}

// tree-sitter.ts:7881-7895: Java `interface J extends K, L<T>` extends each `type_list` entry by its base name.
#[test]
fn java_extends_interfaces_extend_each_listed_type() {
    let source = "interface J extends K, L<T> {}";
    let found = links("java", Language::Java, source, "extends_interfaces", "extends K, L<T>");
    assert_eq!(found, named(&[("K", Extends), ("L", Extends)]));
}

// tree-sitter.ts:7899-7916: TS `interface R<T> extends Base, ns.Shape, Store<T>`; a generic type by its `name`.
#[test]
fn a_ts_extends_type_clause_extends_each_type() {
    let source = "interface R<T> extends Base, ns.Shape, Store<T> {}";
    let clause = "extends Base, ns.Shape, Store<T>";
    let found = links("typescript", Language::Typescript, source, "extends_type_clause", clause);
    assert_eq!(found, named(&[("Base", Extends), ("ns.Shape", Extends), ("Store", Extends)]));
}

// tree-sitter.ts:7917-7940 (#1043): C++ bases skip access specifiers and drop template arguments.
#[test]
fn cpp_base_classes_drop_access_specifiers_and_template_arguments() {
    let source = "class D : public Base, private ns::Tpl<int>, Other<T> {};";
    let clause = ": public Base, private ns::Tpl<int>, Other<T>";
    let found = links("cpp", Language::Cpp, source, "base_class_clause", clause);
    assert_eq!(found, named(&[("Base", Extends), ("ns::Tpl", Extends), ("Other", Extends)]));
}

// tree-sitter.ts:7942-7964: Java `implements Store<String>, I` implements each `type_list` entry by its base name.
#[test]
fn java_super_interfaces_implement_each_listed_type() {
    let source = "class A implements Store<String>, I {}";
    let found = links("java", Language::Java, source, "super_interfaces", "implements Store<String>, I");
    assert_eq!(found, named(&[("Store", Implements), ("I", Implements)]));
}

// tree-sitter.ts:7942-7964: a TS `implements_clause` has no type list; each named child is implemented.
#[test]
fn a_ts_implements_clause_implements_each_child() {
    let source = "class C implements ns.Other<number>, I {}";
    let clause = "implements ns.Other<number>, I";
    let found = links("typescript", Language::Typescript, source, "implements_clause", clause);
    assert_eq!(found, named(&[("ns.Other", Implements), ("I", Implements)]));
}

// tree-sitter.ts:7966-7982: a Python class's bases are its identifier and attribute arguments; a keyword is no base.
#[test]
fn python_class_bases_skip_keyword_arguments() {
    let source = "class Flask(Scaffold, m.Mixin, metaclass=M):\n    pass\n";
    let list = "(Scaffold, m.Mixin, metaclass=M)";
    let found = links("python", Language::Python, source, "argument_list", list);
    assert_eq!(found, named(&[("Scaffold", Extends), ("m.Mixin", Extends)]));
}

// tree-sitter.ts:7968: an argument list under anything but a class definition names no base.
#[test]
fn a_python_argument_list_outside_a_class_names_no_base() {
    let source = "class Flask(Scaffold):\n    pass\n";
    let found = links_under("python", Language::Python, source, ("argument_list", "(Scaffold)"), Some("call"));
    assert!(found.is_empty());
}

// tree-sitter.ts:7983-8000: a Go interface element of one named type embeds it; a union or `~T` is a type set.
#[test]
fn a_go_interface_embeds_a_single_named_type_only() {
    let source = "package x\ntype I interface { IRoutes; ~int; A | B; io.Reader }\n";
    let go = |text: &str| links("go", Language::Go, source, "type_elem", text);
    assert_eq!(go("IRoutes"), named(&[("IRoutes", Extends)]));
    assert_eq!(go("io.Reader"), named(&[("Reader", Extends)]));
    assert!(go("~int").is_empty());
    assert!(go("A | B").is_empty());
}

// tree-sitter.ts:8002-8021: a Go struct field with no name embeds its type; a named field does not.
#[test]
fn a_go_struct_embeds_unnamed_fields_only() {
    let source = "package x\ntype S struct { Base; *Head; name string }\n";
    let go = |text: &str| links("go", Language::Go, source, "field_declaration", text);
    assert_eq!(go("Base"), named(&[("Base", Extends)]));
    assert_eq!(go("*Head"), named(&[("Head", Extends)]));
    assert!(go("name string").is_empty());
}

// tree-sitter.ts:8023-8055: Rust supertraits by trait name, a generic or higher-ranked one by its inner type
// identifier (also the position); a lifetime bound names no trait.
#[test]
fn rust_supertraits_link_by_trait_name() {
    let source = "trait A: Super + Deserialize<'de> + for<'de> Visit<'de> + 'static {}";
    let bounds = ": Super + Deserialize<'de> + for<'de> Visit<'de> + 'static";
    let found = links_under("rust", Language::Rust, source, ("trait_bounds", bounds), None);
    let expected: Vec<(String, EdgeKind, String)> = ["Super", "Deserialize", "Visit"]
        .iter()
        .map(|name| (name.to_string(), Extends, "type_identifier".to_string()))
        .collect();
    assert_eq!(found, expected);
}

// tree-sitter.ts:8084-8104: C# bases all extend; a generic base by its identifier, a qualified one by its text.
#[test]
fn csharp_bases_all_extend() {
    let source = "class Movie : BaseItem, IPlugin, ClientBase<T>, Ns.IThing {}";
    let list = ": BaseItem, IPlugin, ClientBase<T>, Ns.IThing";
    let found = links("csharp", Language::Csharp, source, "base_list", list);
    let expected = [("BaseItem", Extends), ("IPlugin", Extends), ("ClientBase", Extends), ("Ns.IThing", Extends)];
    assert_eq!(found, named(&expected));
}

// tree-sitter.ts:8105-8125: Kotlin `: Bar(), Baz, a.Qux` extends the first type identifier of each user type; a
// `by` delegation links nothing.
#[test]
fn kotlin_delegation_specifiers_extend_their_first_type_identifier() {
    let source = "class A : Bar(), Baz, a.Qux, I by impl\n";
    let kotlin = |text: &str| links("kotlin", Language::Kotlin, source, "delegation_specifier", text);
    assert_eq!(kotlin("Bar()"), named(&[("Bar", Extends)]));
    assert_eq!(kotlin("Baz"), named(&[("Baz", Extends)]));
    assert_eq!(kotlin("a.Qux"), named(&[("a", Extends)]));
    assert!(kotlin("I by impl").is_empty());
}

// tree-sitter.ts:8127-8147: a Swift `: Kit.Runner<Int>` extends the dotted path without arguments, at the user type.
#[test]
fn a_swift_inheritance_specifier_extends_its_dotted_path() {
    let source = "class A: Kit.Runner<Int>, B {}\n";
    let found = links_under("swift", Language::Swift, source, ("inheritance_specifier", "Kit.Runner<Int>"), None);
    assert_eq!(found, [("Kit.Runner".to_string(), Extends, "user_type".to_string())]);
    let plain = links("swift", Language::Swift, source, "inheritance_specifier", "B");
    assert_eq!(plain, named(&[("B", Extends)]));
}

// tree-sitter.ts:8149-8162: a JavaScript `class_heritage` holds its base as a bare identifier.
#[test]
fn a_javascript_heritage_identifier_extends() {
    let source = "class Foo extends Bar {}";
    let found = links("javascript", Language::Javascript, source, "identifier", "Bar");
    assert_eq!(found, named(&[("Bar", Extends)]));
}

// tree-sitter.ts:8151-8154: an identifier anywhere but under `class_heritage`, such as the class's own name, links
// nothing.
#[test]
fn an_identifier_outside_a_heritage_links_nothing() {
    let source = "class Foo extends Bar {}";
    assert!(links("javascript", Language::Javascript, source, "identifier", "Foo").is_empty());
}

// tree-sitter.ts:7797-8170: a child that is no supertype clause, such as a class body, links nothing.
#[test]
fn a_child_that_is_no_clause_links_nothing() {
    let source = "class Foo extends Bar {}";
    assert!(links("javascript", Language::Javascript, source, "class_body", "{}").is_empty());
}

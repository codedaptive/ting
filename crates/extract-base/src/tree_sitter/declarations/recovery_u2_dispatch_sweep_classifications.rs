// codechi:test zit
//! Recovery U2, dispatch sweep: each classification of a class-type node (f2b04c92 tree-sitter.ts:1684-1702) that
//! recovery_u2_controls_hooks.rs does not already assert (it asserts `interface` and the `class` default). Each
//! fixture is the language whose own grammar parses that shape as a class-type node: Swift writes `struct` and `enum`
//! as `class_declaration`, Scala a `trait_definition`, Ruby a `module`.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use crate::tree_sitter::LanguageHooks;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

struct Classified(NodeKind);
impl LanguageHooks for Classified {
    fn classify_class(&self, _node: Node) -> NodeKind {
        self.0
    }
}

fn classified(
    grammar_id: &'static str,
    language: Language,
    classes: &'static [&'static str],
    kind: NodeKind,
) -> Native {
    let mut native = Native::new(grammar_id, language);
    native.classes = classes;
    native.hooks = Box::new(Classified(kind));
    native
}

// Guard (tree-sitter.ts:1688-1689): a `struct` classification extracts a Struct.
#[test]
fn guard_recovery_u2_a_struct_classified_class_node_is_a_struct() {
    let native = classified("swift", Language::Swift, &["class_declaration"], NodeKind::Struct);
    let result = extract_checked("src/A.swift", "struct S {}", &native);
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct]);
}

// Guard (tree-sitter.ts:1690-1691): an `enum` classification extracts an Enum.
#[test]
fn guard_recovery_u2_an_enum_classified_class_node_is_an_enum() {
    let native = classified("swift", Language::Swift, &["class_declaration"], NodeKind::Enum);
    let result = extract_checked("src/A.swift", "enum E { case a }", &native);
    assert_eq!(kinds_named(&result, "E"), [NodeKind::Enum]);
}

// Guard (tree-sitter.ts:1694-1695): a `trait` classification extracts a Trait.
#[test]
fn guard_recovery_u2_a_trait_classified_class_node_is_a_trait() {
    let native = classified("scala", Language::Scala, &["trait_definition"], NodeKind::Trait);
    let result = extract_checked("src/A.scala", "trait T {\n}\n", &native);
    assert_eq!(kinds_named(&result, "T"), [NodeKind::Trait]);
}

// Guard (tree-sitter.ts:1696-1697): a `module` classification extracts a Module.
#[test]
fn guard_recovery_u2_a_module_classified_class_node_is_a_module() {
    let native = classified("ruby", Language::Ruby, &["module"], NodeKind::Module);
    let result = extract_checked("src/a.rb", "module M\nend\n", &native);
    assert_eq!(kinds_named(&result, "M"), [NodeKind::Module]);
}

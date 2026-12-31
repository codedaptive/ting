// codechi:test zit
//! `extends_clause_links` on each language's native clause (f2b04c92 tree-sitter.ts:7816-7898).

use super::extends_clause_links::extends_clause_links;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use ::shared::EdgeKind;
use ::shared::Language;
use crate::tree_sitter::WalkSource;

/// Each link of the first `clause` node of `source` as (name, kind, the target's text).
fn links(grammar: &str, language: Language, clause: &str, source: &str) -> Vec<(String, EdgeKind, String)> {
    let mut found = Vec::new();
    with_syntax(grammar, source, |root| {
        let clause = find(root, clause).expect("clause");
        found = extends_clause_links(clause, &WalkSource::utf8(source), language)
            .into_iter()
            .map(|(name, kind, at)| (name, kind, source[at.byte_range()].to_string()))
            .collect();
    });
    found
}

fn extends(name: &str, at: &str) -> (String, EdgeKind, String) {
    (name.to_string(), EdgeKind::Extends, at.to_string())
}

// Pinned (tree-sitter.ts:7833-7846): Scala links every `with` supertype, each by its base type name.
#[test]
fn scala_links_every_with_supertype_by_base_name() {
    let found = links("scala", Language::Scala, "extends_clause", "class A extends B[Int] with C with d.E\n");
    assert_eq!(found, [extends("B", "B[Int]"), extends("C", "C"), extends("E", "d.E")]);
}

// Pinned (tree-sitter.ts:7855-7879): Dart's superclass extends its base and implements each `with` mixin.
#[test]
fn dart_superclass_extends_its_base_and_implements_its_mixins() {
    let found = links("dart", Language::Dart, "superclass", "class C extends Base with M1, M2 {}\n");
    let implements = |name: &str| (name.to_string(), EdgeKind::Implements, name.to_string());
    assert_eq!(found, [extends("Base", "Base"), implements("M1"), implements("M2")]);
}

// Pinned (tree-sitter.ts:7883-7887): a `type_list` names each entry, a generic one by its base name.
#[test]
fn java_interface_extends_each_type_list_entry() {
    let found = links("java", Language::Java, "extends_interfaces", "interface I extends A, B<T> {}\n");
    assert_eq!(found, [extends("A", "A"), extends("B", "B<T>")]);
}

// Pinned (tree-sitter.ts:7883-7887): without a type list the clause names its first named child (`Store<T>` is
// `Store`).
#[test]
fn single_superclass_is_named_by_its_base() {
    let found = links("java", Language::Java, "superclass", "class K extends Store<T> {}\n");
    assert_eq!(found, [extends("Store", "Store<T>")]);
    let found = links("php", Language::Php, "base_clause", "<?php class K extends Base {}\n");
    assert_eq!(found, [extends("Base", "Base")]);
}
